//! Pokémon sprites, fetched at runtime from PokeAPI's sprite repo (same source
//! as the LivingDex web tracker) and cached on disk. Nothing is bundled.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

const BASE_URL: &str =
    "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/versions/";
const WORKERS: usize = 4;

/// Which picture of a species: the default one (Rojo/Azul up to #151, Cristal
/// after), one game's, the shiny one, or one Unown letter (0 = A).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Art {
    Default,
    RedBlue,
    Yellow,
    Gold,
    Silver,
    Crystal,
    Shiny,
    Unown(u8),
}

impl Art {
    /// Path under `BASE_URL` (without `.png`) and cache file name.
    fn path(self, id: u16) -> (String, String) {
        let dir = match self {
            Art::Default if id <= 151 => "generation-i/red-blue/transparent",
            Art::RedBlue => "generation-i/red-blue/transparent",
            Art::Yellow => "generation-i/yellow/transparent",
            Art::Gold => "generation-ii/gold/transparent",
            Art::Silver => "generation-ii/silver/transparent",
            Art::Shiny => "generation-ii/crystal/transparent/shiny",
            Art::Default | Art::Crystal | Art::Unown(_) => "generation-ii/crystal/transparent",
        };
        let name = match self {
            Art::Unown(l) => format!("{id}-{}", char::from(b'a' + l)),
            _ => id.to_string(),
        };
        let file = match self {
            Art::Default => format!("{name}.png"),
            _ => format!("{}-{name}.png", dir.replace('/', "_")),
        };
        (format!("{dir}/{name}"), file)
    }
}

type Key = (u16, Art);

pub struct Sprite {
    pub color: TextureHandle,
    /// Same shape, every pixel white; tint it to draw the "not caught" silhouette.
    pub silhouette: TextureHandle,
}

pub struct Sprites {
    textures: HashMap<Key, Sprite>,
    tx: mpsc::Sender<(Key, image::RgbaImage)>,
    rx: mpsc::Receiver<(Key, image::RgbaImage)>,
    failed: Arc<AtomicUsize>,
    ctx: egui::Context,
    cache_dir: Option<PathBuf>,
    /// Extra pictures already asked for with [`Sprites::request`].
    requested: std::cell::RefCell<std::collections::HashSet<Key>>,
}

impl Sprites {
    /// Start background loading of sprites for dex numbers `ids`.
    pub fn start(ctx: &egui::Context, cache_dir: Option<PathBuf>, ids: Vec<u16>) -> Self {
        let (tx, rx) = mpsc::channel();
        let queue = Arc::new(Mutex::new(ids));
        let failed = Arc::new(AtomicUsize::new(0));
        if let Some(dir) = &cache_dir {
            let _ = std::fs::create_dir_all(dir);
        }
        for _ in 0..WORKERS {
            let (tx, queue, failed, ctx, dir) = (
                tx.clone(),
                queue.clone(),
                failed.clone(),
                ctx.clone(),
                cache_dir.clone(),
            );
            std::thread::spawn(move || {
                while let Some(id) = queue.lock().ok().and_then(|mut q| q.pop()) {
                    match fetch((id, Art::Default), dir.as_ref()) {
                        Some(img) => {
                            if tx.send(((id, Art::Default), img)).is_err() {
                                break;
                            }
                            ctx.request_repaint();
                        }
                        None => {
                            failed.fetch_add(1, Ordering::Relaxed);
                            ctx.request_repaint();
                        }
                    }
                }
            });
        }
        Self {
            textures: HashMap::new(),
            tx,
            rx,
            failed,
            ctx: ctx.clone(),
            cache_dir,
            requested: Default::default(),
        }
    }

    /// The picture `art` of species `id`, downloading it in the background the
    /// first time it is asked for.
    pub fn art(&self, id: u16, art: Art) -> Option<&Sprite> {
        let key = (id, art);
        if art != Art::Default && self.requested.borrow_mut().insert(key) {
            let (tx, ctx, dir) = (self.tx.clone(), self.ctx.clone(), self.cache_dir.clone());
            std::thread::spawn(move || {
                if let Some(img) = fetch(key, dir.as_ref()) {
                    let _ = tx.send((key, img));
                    ctx.request_repaint();
                }
            });
        }
        self.textures.get(&key)
    }

    /// Upload any sprites that finished loading. Call once per frame.
    pub fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((key, img)) = self.rx.try_recv() {
            let id = format!("{}{:?}", key.0, key.1);
            let size = [img.width() as usize, img.height() as usize];
            let color = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            let white: Vec<u8> = img
                .as_raw()
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [255, 255, 255, p[3]])
                .collect();
            let silhouette = ColorImage::from_rgba_unmultiplied(size, &white);
            self.textures.insert(
                key,
                Sprite {
                    color: ctx.load_texture(format!("spr{id}"), color, TextureOptions::NEAREST),
                    silhouette: ctx.load_texture(
                        format!("sil{id}"),
                        silhouette,
                        TextureOptions::NEAREST,
                    ),
                },
            );
        }
    }

    pub fn get(&self, id: u16) -> Option<&Sprite> {
        self.textures.get(&(id, Art::Default))
    }

    pub fn failed(&self) -> usize {
        self.failed.load(Ordering::Relaxed)
    }
}

fn fetch((id, art): Key, cache_dir: Option<&PathBuf>) -> Option<image::RgbaImage> {
    let (path, file) = art.path(id);
    let cached = cache_dir.map(|d| d.join(file));
    let bytes = match cached.as_ref().and_then(|p| std::fs::read(p).ok()) {
        Some(b) => b,
        None => {
            let b = ureq::get(format!("{BASE_URL}{path}.png"))
                .header("User-Agent", "livingdex-tracker")
                .call()
                .ok()?
                .into_body()
                .read_to_vec()
                .ok()?;
            if let Some(p) = &cached {
                let _ = std::fs::write(p, &b);
            }
            b
        }
    };
    match image::load_from_memory(&bytes) {
        Ok(img) => Some(img.to_rgba8()),
        Err(_) => {
            // Corrupt cache entry: drop it so the next run downloads it again.
            if let Some(p) = &cached {
                let _ = std::fs::remove_file(p);
            }
            None
        }
    }
}
