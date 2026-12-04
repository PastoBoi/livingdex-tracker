//! Pestaña "Jugar": el juego a la izquierda y, a la derecha, un panel al estilo
//! del DexNav de Rubí Omega / Zafiro Alfa con los Pokémon de la zona actual.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use dex_core::gen1::encounters::{Encounter, Method};
use dex_core::gen2::trees::{self, TreeKind};
use dex_core::live::{self, LiveState, Map, TimeOfDay, Version};
use dex_core::{DexEntry, Status, TrackedSave};
use eframe::egui::{
    self, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke,
};

use crate::controls::{self, Action, Capture};
use crate::emulator::{Emulator, OpenError, SCREEN_H, SCREEN_W};
use crate::{
    double_frame, icon, location_label, pixel_text, pixel_text_plain, pokeball, TrackerApp, ACCENT,
    CARD, HOVER, INK, LINE, MUTE, OK, WARN,
};

pub const PANEL_W: f32 = 300.0;
const SLOT_COLS: usize = 4;
const SNAPSHOT_EVERY: Duration = Duration::from_millis(400);
const TOAST_SECS: f32 = 5.0;

/// Estado de la pestaña Jugar.
#[derive(Default)]
pub struct PlayState {
    pub emu: Option<Emulator>,
    pub live: Option<LiveState>,
    pub error: Option<String>,
    pub selected: Option<u16>,
    last_snapshot: Option<Instant>,
    toasts: Vec<(String, Instant)>,
    /// Último mapa visto, para elegir de nuevo el primero de la zona al cambiar.
    last_map: Option<Map>,
    /// Avance rápido fijado con el botón (además de mantener la tecla).
    pub ff_locked: bool,
    /// Ventana de configuración de controles abierta.
    pub show_controls: bool,
    /// Ventana del reloj (Gen 2) abierta, con el día / hora / minuto elegidos.
    clock: Option<(u8, u8, u8)>,
    /// Ocultar las marcas de árboles de Cabezazo sobre la pantalla.
    hide_trees: bool,
    /// Casilla del jugador, dirección y scroll del último instante entre
    /// pasos; al caminar las marcas se desplazan con el scroll desde aquí.
    tree_anchor: Option<(u8, u8, u8, u8, u8)>,
}

/// En mapas con árboles de Cabezazo (Gen 2): el ID del entrenador, para
/// saber qué árboles son raros.
fn headbutt_id(live: &LiveState, version: Version) -> Option<u16> {
    live::encounters(live.map, version, live.time)
        .iter()
        .any(|e| e.method == Method::HeadbuttRare)
        .then_some(live.save.trainer_id)
}

const WEEKDAYS: [&str; 7] = ["Dom", "Lun", "Mar", "Mié", "Jue", "Vie", "Sáb"];

pub(crate) fn method_label(m: Method) -> &'static str {
    match m {
        Method::Grass => "Hierba alta",
        Method::Cave => "Caminando",
        Method::Surf => "Surf",
        Method::OldRod => "Caña vieja",
        Method::GoodRod => "Caña buena",
        Method::SuperRod => "Supercaña",
        Method::Headbutt => "Cabezazo",
        Method::HeadbuttRare => "Cabezazo · árbol raro ★",
        Method::RockSmash => "Golpe Roca",
        Method::Swarm => "Enjambre",
        Method::BugContest => "Concurso de Bichos",
        Method::Roaming => "Errante",
        Method::Static => "Encuentro fijo",
        Method::Gift => "Regalo",
        Method::Prize => "Premio del Casino",
        Method::Trade => "Intercambio",
    }
}

pub(crate) fn version_label(v: Version) -> &'static str {
    match v {
        Version::Red => "Rojo",
        Version::Blue => "Azul",
        Version::Yellow => "Amarillo",
        Version::Gold => "Oro",
        Version::Silver => "Plata",
        Version::Crystal => "Cristal",
    }
}

fn open_error_text(e: &OpenError) -> String {
    match e {
        OpenError::Read(e) => format!("No se pudo leer la ROM: {e}"),
        OpenError::NotAGameBoyRom(e) => format!("No parece una ROM de Game Boy compatible ({e})."),
    }
}

/// Carpeta donde la app guarda sus copias de las partidas.
pub fn saves_dir() -> Option<PathBuf> {
    eframe::storage_dir(crate::APP_NAME).map(|d| d.join("partidas"))
}

impl TrackerApp {
    /// Abre `rom` jugando sobre `save`, una de las partidas de la app.
    pub(crate) fn open_rom(&mut self, rom: PathBuf, save: PathBuf) {
        // Cierra (y guarda) la partida anterior antes de abrir otra.
        self.play.emu = None;
        self.play.live = None;
        self.play.last_map = None;
        let original = crate::slots::original(&rom, &save);
        match Emulator::open(&rom, &save, original) {
            Ok(emu) => {
                self.play.error = None;
                self.play.emu = Some(emu);
            }
            Err(e) => self.play.error = Some(open_error_text(&e)),
        }
    }

    /// Correr el emulador y leer la memoria. Se llama en cada frame, en cualquier pestaña.
    pub(crate) fn tick_play(&mut self, ctx: &egui::Context, take_input: bool) {
        let Some(emu) = &mut self.play.emu else {
            return;
        };
        // El juego solo recibe la entrada en primer plano y sin la ventana de controles.
        let take_input = take_input && !self.play.show_controls && self.play.clock.is_none();
        let input = if take_input {
            ctx.input(|i| self.controls.read(i))
        } else {
            controls::Input::default()
        };
        let speed = if self.play.ff_locked || input.fast_forward {
            self.controls.bindings.ff_speed
        } else {
            1
        };
        emu.step(input.held, input.tapped, speed);
        if !emu.paused {
            ctx.request_repaint();
        }

        let due = self
            .play
            .last_snapshot
            .is_none_or(|t| t.elapsed() >= SNAPSHOT_EVERY);
        if !due || emu.version.is_none() {
            return;
        }
        self.play.last_snapshot = Some(Instant::now());
        let Some(live) = emu.snapshot() else {
            self.play.live = None;
            return;
        };
        if let Some(prev) = &self.play.live {
            for name in new_catches(&prev.save, &live.save) {
                self.play.toasts.push((name, Instant::now()));
            }
        }
        if self.play.last_map != Some(live.map) {
            self.play.last_map = Some(live.map);
            self.play.selected = None;
        }
        // Las vistas Lista / Cajas y el dock siguen a la partida en vivo.
        self.save = Some(live.save.clone());
        self.error = None;
        self.play.live = Some(live);
    }

    pub(crate) fn play_view(&mut self, ui: &mut egui::Ui) {
        if self.play.emu.is_none() {
            self.play_home(ui);
            return;
        }
        let full = ui.available_size();
        let screen_w = (full.x - PANEL_W - 24.0).max(SCREEN_W as f32);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(screen_w);
                self.screen(ui, screen_w, full.y);
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_width(PANEL_W);
                egui::ScrollArea::vertical()
                    .id_salt("dexnav")
                    .auto_shrink(false)
                    .show(ui, |ui| self.dexnav(ui));
            });
        });
    }

    fn play_home(&mut self, ui: &mut egui::Ui) {
        let w = ui.available_width().min(640.0);
        let mut go_home = false;
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            pixel_text(ui, "JUGAR", 36.0);
            ui.add_space(16.0);
            ui.set_max_width(w);
            double_frame(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Elige un juego en Inicio y juega aquí mismo.").size(16.0));
                    ui.label(
                        RichText::new(
                            "Mientras juegas, el panel de la derecha te muestra los Pokémon de la zona \
                             donde estás y cuáles te faltan, y se actualiza al capturarlos.",
                        )
                        .color(MUTE),
                    );
                    ui.label(
                        RichText::new(
                            "Los juegos salen de tu carpeta de ROMs. Si junto a la ROM hay un .sav con el \
                             mismo nombre, la partida «Principal» lo usa y lo sobrescribe al guardar (la \
                             primera vez deja una copia .sav.livingdex.bak).",
                        )
                        .color(MUTE),
                    );
                    ui.add_space(10.0);
                    if ui.button(RichText::new(format!("{} Elegir juego", icon::HOUSE)).size(16.0)).clicked() {
                        go_home = true;
                    }
                });
            });
            if let Some(err) = &self.play.error {
                crate::aviso(ui, err);
            }
        });
        if go_home {
            self.go_home();
        }
    }

    // ------------------------------------------------------------ pantalla

    fn screen(&mut self, ui: &mut egui::Ui, w: f32, h: f32) {
        let tree_id = match (
            &self.play.live,
            self.play.emu.as_ref().and_then(|e| e.version),
        ) {
            (Some(l), Some(v)) if !self.play.hide_trees => headbutt_id(l, v),
            _ => None,
        };
        let Some(emu) = &mut self.play.emu else {
            return;
        };
        let now = emu.player_tile();
        match now {
            Some(t) if t.3 % 16 == 0 && t.4 % 16 == 0 => self.play.tree_anchor = now,
            Some(_) => {}
            None => self.play.tree_anchor = None,
        }
        let anchor = self.play.tree_anchor;
        let max_h = (h - 70.0).max(SCREEN_H as f32);
        let fit = (w / SCREEN_W as f32).min(max_h / SCREEN_H as f32);
        let scale = if fit >= 2.0 {
            fit.floor()
        } else {
            fit.max(1.0)
        };
        let size = vec2(SCREEN_W as f32, SCREEN_H as f32) * scale;
        let tex = emu.texture(ui.ctx()).clone();
        ui.horizontal(|ui| {
            ui.add_space(((w - size.x) / 2.0 - 8.0).max(0.0));
            egui::Frame::new()
                .stroke(Stroke::new(2.0, INK))
                .corner_radius(10)
                .inner_margin(6)
                .fill(Color32::BLACK)
                .show(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    egui::Image::new(&tex).paint_at(ui, rect);
                    if let (Some(id), Some(a), Some(t), false) = (tree_id, anchor, now, emu.paused)
                    {
                        // Scroll desde el ancla, en píxeles (con signo).
                        let shift = vec2(
                            -f32::from(t.3.wrapping_sub(a.3) as i8),
                            -f32::from(t.4.wrapping_sub(a.4) as i8),
                        );
                        tree_marks(
                            &ui.painter_at(rect),
                            rect,
                            scale,
                            id,
                            (a.0, a.1, t.2),
                            shift,
                        );
                    }
                    if emu.speed() > 1 && !emu.paused {
                        ui.painter().text(
                            rect.right_top() + vec2(-10.0, 8.0),
                            Align2::RIGHT_TOP,
                            format!("{} ×{}", icon::FAST_FORWARD, emu.speed()),
                            FontId::monospace(18.0),
                            ACCENT,
                        );
                    }
                    if emu.paused {
                        ui.painter()
                            .rect_filled(rect, 0, Color32::from_black_alpha(140));
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            "PAUSA",
                            FontId::monospace(28.0),
                            ACCENT,
                        );
                    }
                });
        });

        ui.add_space(4.0);
        let mut other_rom = false;
        let ff_speed = self.controls.bindings.ff_speed;
        let ff_key = self
            .controls
            .bindings
            .key(Action::FastForward)
            .map_or_else(String::new, |k| format!(" (o mantén {})", k.name()));
        ui.horizontal_wrapped(|ui| {
            let label = if emu.paused { format!("{} Continuar", icon::PLAY) } else { format!("{} Pausa", icon::PAUSE) };
            if ui.button(label).clicked() {
                emu.paused = !emu.paused;
            }
            let ff = ui
                .selectable_label(self.play.ff_locked, format!("{} ×{ff_speed}", icon::FAST_FORWARD))
                .on_hover_text(format!("Avance rápido fijo{ff_key}"));
            if ff.clicked() {
                self.play.ff_locked = !self.play.ff_locked;
            }
            if ui.button(format!("{} Controles", icon::GEAR)).clicked() {
                self.play.show_controls = true;
            }
            if tree_id.is_some() || self.play.hide_trees {
                let on = !self.play.hide_trees;
                if ui
                    .selectable_label(on, format!("{} Árboles", icon::TREE))
                    .on_hover_text("Marca en pantalla los árboles de Cabezazo: ★ raro, • bueno")
                    .clicked()
                {
                    self.play.hide_trees = on;
                }
            }
            if emu.version.is_some_and(Version::is_color)
                && ui
                    .button(format!("{} Reloj", icon::CLOCK))
                    .on_hover_text("Cambia el día y la hora del juego")
                    .clicked()
            {
                self.play.clock = Some(emu.game_clock().unwrap_or_else(local_time));
            }
            ui.menu_button("Trucos", |ui| {
                for (candy, label, ok) in [
                    (true, "99 Caramelos raros", "Tienes 99 Caramelos raros en la mochila"),
                    (false, "Dinero al máximo", "Tienes 999.999 ₽"),
                ] {
                    if ui.button(label).clicked() {
                        let msg = match emu.cheat(candy) {
                            Ok(()) => format!("{ok} (guarda en el juego para conservarlo)"),
                            Err(e) => e,
                        };
                        self.play.toasts.push((msg, Instant::now()));
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text("Caramelos raros y dinero; se quedan al guardar en el juego");
            if emu.has_audio() {
                let muted = emu.muted();
                if ui.button(if muted { format!("{} Sin sonido", icon::MUTED) } else { format!("{} Sonido", icon::SOUND) }).clicked() {
                    emu.set_muted(!muted);
                }
            }
            if ui
                .button(format!("{} Reiniciar", icon::RESET))
                .on_hover_text("Reinicia la consola (como apagar y encender). Lo no guardado en el juego se pierde.")
                .clicked()
            {
                emu.reset();
            }
            other_rom = ui
                .button(format!("{} Cambiar juego", icon::HOUSE))
                .on_hover_text("Vuelve a Inicio para elegir otro juego o partida")
                .clicked();
        });
        if other_rom {
            self.go_home();
            return;
        }
        if let Some(err) = &self.play.error {
            crate::aviso(ui, err);
        }
        let Some(emu) = &self.play.emu else {
            return;
        };
        ui.label(
            RichText::new(controls_hint(&self.controls))
                .color(MUTE)
                .small(),
        );
        let source = format!(
            "Partida: {} (copia de la app)",
            emu.save_copy
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
        );
        let also = match &emu.original {
            Some(o) => format!("\ny también sobrescribe {}", o.display()),
            None => "\nTus .sav originales no se tocan.".to_owned(),
        };
        ui.label(RichText::new(source).color(MUTE).small())
            .on_hover_text(format!(
                "La app guarda en {}{also}",
                emu.save_copy.display()
            ));
        if let Some(e) = &emu.save_error {
            crate::aviso(
                ui,
                &format!("No se pudo guardar la copia de la partida: {e}"),
            );
        }
    }

    // ------------------------------------------------------------ DexNav

    fn dexnav(&mut self, ui: &mut egui::Ui) {
        self.play
            .toasts
            .retain(|(_, t)| t.elapsed().as_secs_f32() < TOAST_SECS);
        for (msg, _) in &self.play.toasts {
            toast(ui, msg);
        }

        let Some(emu) = &self.play.emu else {
            return;
        };
        let Some(version) = emu.version else {
            crate::aviso(
                ui,
                &format!(
                    "«{}» no es Pokémon Rojo, Azul, Amarillo, Oro, Plata ni Cristal internacional. Puedes jugar, pero el panel de \
                     zona solo funciona con esas versiones por ahora.",
                    emu.title
                ),
            );
            return;
        };
        let Some(live) = &self.play.live else {
            double_frame(ui, |ui| {
                pixel_text_plain(ui, "DexNav", 14.0, ACCENT);
                ui.label(
                    RichText::new("Esperando a que cargues tu partida o empieces una nueva…")
                        .color(MUTE),
                );
            });
            return;
        };

        let map = live.map;
        let name = live::map_name(map, version).unwrap_or("Zona desconocida");
        let here = live::encounters(map, version, live.time);
        let other = live::other_version_only(map, version, live.time);
        let save = &live.save;

        let mut species: Vec<u16> = here.iter().map(|e| e.dex).collect();
        species.sort_unstable();
        species.dedup();
        let held = species
            .iter()
            .filter(|&&d| entry(save, d).is_some_and(|e| e.status() == Status::Held))
            .count();

        double_frame(ui, |ui| {
            ui.horizontal(|ui| {
                pixel_text_plain(ui, "◎", 16.0, ACCENT);
                ui.label(RichText::new(name).size(17.0).strong().color(INK));
            });
            ui.label(
                RichText::new(format!(
                    "Pokémon {}{}",
                    version_label(version),
                    match live.time {
                        Some(TimeOfDay::Morning) => " · Mañana",
                        Some(TimeOfDay::Day) => " · Día",
                        Some(TimeOfDay::Night) => " · Noche",
                        None => "",
                    }
                ))
                .color(MUTE)
                .small(),
            );
            if !species.is_empty() {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(ui.available_width() - 56.0, 8.0),
                        Sense::hover(),
                    );
                    zone_bar(ui.painter(), rect, held, species.len());
                    ui.label(
                        RichText::new(format!("{held}/{}", species.len()))
                            .color(ACCENT)
                            .strong(),
                    );
                });
            }
        });

        if here.is_empty() && other.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new("Aquí no aparecen Pokémon salvajes.").color(MUTE));
            return;
        }

        if self.play.selected.is_none() {
            self.play.selected = here.first().map(|e| e.dex);
        }
        let mut clicked = None;
        for method in Method::ALL {
            let mut list: Vec<&Encounter> = here.iter().filter(|e| e.method == method).collect();
            list.dedup_by_key(|e| e.dex);
            if list.is_empty() {
                continue;
            }
            section(ui, method_label(method));
            if method == Method::HeadbuttRare {
                tree_help(
                    ui,
                    save.trainer_id,
                    self.play.tree_anchor.map(|a| (a.0, a.1, a.2)),
                );
            }
            if let Some(d) = self.slot_grid(ui, save, list.iter().map(|e| e.dex), false) {
                clicked = Some(d);
            }
        }
        if let (false, Some(o)) = (other.is_empty(), version.other()) {
            section(ui, &format!("Solo en {}", version_label(o)));
            if let Some(d) = self.slot_grid(ui, save, other.iter().map(|e| e.dex), true) {
                clicked = Some(d);
            }
        }
        if clicked.is_some() {
            self.play.selected = clicked;
        }

        if let Some(dex) = self.play.selected {
            ui.add_space(8.0);
            let info: Vec<&Encounter> = here.iter().filter(|e| e.dex == dex).collect();
            let other_info = other.iter().find(|e| e.dex == dex);
            if let Some(e) = entry(save, dex) {
                detail(ui, e, &info, other_info.and(version.other()));
            }
        }
    }

    /// Cuadrícula de iconos. Devuelve el número de Pokédex pulsado, si hay.
    fn slot_grid(
        &self,
        ui: &mut egui::Ui,
        save: &TrackedSave,
        dexes: impl Iterator<Item = u16>,
        other_version: bool,
    ) -> Option<u16> {
        let dexes: Vec<u16> = dexes.collect();
        let gap = 6.0;
        let s = (ui.available_width() - gap * (SLOT_COLS as f32 - 1.0)) / SLOT_COLS as f32;
        let mut clicked = None;
        for row in dexes.chunks(SLOT_COLS) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &dex in row {
                    if let Some(e) = entry(save, dex) {
                        if self.dexnav_slot(ui, e, s, other_version) {
                            clicked = Some(dex);
                        }
                    }
                }
            });
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
        clicked
    }

    fn dexnav_slot(&self, ui: &mut egui::Ui, e: &DexEntry, s: f32, other_version: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), Sense::click());
        let selected = self.play.selected == Some(e.dex);
        let p = ui.painter();
        let stroke = if selected {
            ACCENT
        } else if resp.hovered() {
            INK
        } else {
            LINE
        };
        let fill = if other_version { CARD } else { HOVER };
        p.rect(
            rect,
            CornerRadius::same(10),
            fill,
            Stroke::new(2.0, stroke),
            egui::StrokeKind::Inside,
        );
        let dim = if other_version { 0.45 } else { 1.0 };
        let spr = Rect::from_center_size(rect.center(), rect.size() * 0.86);
        match (e.status(), self.sprites.get(e.dex)) {
            (Status::Held, Some(_)) => self.paint_sprite(ui, e, spr, dim),
            (Status::Registered, Some(sp)) => {
                egui::Image::new(&sp.color)
                    .tint(Color32::WHITE.gamma_multiply(0.55 * dim))
                    .paint_at(ui, spr);
            }
            (Status::Missing, Some(sp)) if e.seen => {
                egui::Image::new(&sp.silhouette)
                    .tint(Color32::WHITE.gamma_multiply(0.22 * dim))
                    .paint_at(ui, spr);
            }
            (Status::Missing, _) if !e.seen => {
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "?",
                    FontId::monospace(s * 0.4),
                    MUTE.gamma_multiply(dim),
                );
            }
            _ => {
                // Sprite aún sin cargar: número de Pokédex.
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    format!("#{:03}", e.dex),
                    FontId::proportional(12.0),
                    MUTE,
                );
            }
        }
        let corner = rect.right_bottom() + vec2(-11.0, -11.0);
        match e.status() {
            Status::Held => pokeball(p, corner, 7.0, true),
            Status::Registered => {
                p.circle(
                    corner,
                    6.0,
                    WARN,
                    Stroke::new(1.5, Color32::from_gray(0x11)),
                );
            }
            Status::Missing => {}
        }
        let name = if e.seen || e.owned || !e.held.is_empty() {
            e.name
        } else {
            "???"
        };
        resp.on_hover_text(name).clicked()
    }
}

fn entry(save: &TrackedSave, dex: u16) -> Option<&DexEntry> {
    save.entries.get(usize::from(dex).checked_sub(1)?)
}

/// Especies que pasaron a "lo tienes" entre dos lecturas. Si cambió el
/// entrenador o aparecen muchas de golpe, es el juego cargando la partida (menú
/// del título, reinicio), no capturas: no se avisa nada.
fn new_catches(prev: &TrackedSave, now: &TrackedSave) -> Vec<String> {
    const MAX_AT_ONCE: usize = 2; // una captura, o una evolución, a la vez
    if prev.trainer != now.trainer || prev.trainer_id != now.trainer_id {
        return Vec::new();
    }
    let caught: Vec<&DexEntry> = now
        .entries
        .iter()
        .zip(&prev.entries)
        .filter(|(n, p)| n.status() == Status::Held && p.status() != Status::Held)
        .map(|(n, _)| n)
        .collect();
    if caught.len() > MAX_AT_ONCE {
        return Vec::new();
    }
    caught
        .into_iter()
        .map(|n| {
            let place = n
                .held
                .first()
                .map(|h| location_label(h.location))
                .unwrap_or_default();
            format!("¡Ya tienes a {}! ({place})", n.name)
        })
        .collect()
}

fn section(ui: &mut egui::Ui, label: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(label).color(ACCENT).strong());
}

fn toast(ui: &mut egui::Ui, msg: &str) {
    egui::Frame::new()
        .stroke(Stroke::new(2.0, OK))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .fill(Color32::from_rgb(0x1d, 0x2a, 0x22))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(msg).color(Color32::from_rgb(0xbd, 0xf0, 0xcf)));
        });
    ui.add_space(6.0);
}

fn zone_bar(p: &egui::Painter, rect: Rect, held: usize, total: usize) {
    p.rect_filled(rect, 4, Color32::from_gray(0x44));
    let w = rect.width() * held as f32 / total.max(1) as f32;
    if w > 0.0 {
        p.rect_filled(Rect::from_min_size(rect.min, vec2(w, rect.height())), 4, OK);
    }
}

fn detail(ui: &mut egui::Ui, e: &DexEntry, info: &[&Encounter], only_in: Option<Version>) {
    double_frame(ui, |ui| {
        let known = e.seen || e.owned || !e.held.is_empty();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if known { e.name } else { "???" })
                    .strong()
                    .size(15.0)
                    .color(INK),
            );
            ui.label(RichText::new(format!("#{:03}", e.dex)).color(MUTE));
        });
        let (text, color) = match e.status() {
            Status::Held => ("Ya lo tienes".to_owned(), OK),
            Status::Registered => ("Registrado, no lo tienes".to_owned(), WARN),
            Status::Missing if e.seen => (
                "Me falta · visto".to_owned(),
                Color32::from_rgb(0xff, 0x9a, 0x80),
            ),
            Status::Missing => (
                "Me falta · no visto".to_owned(),
                Color32::from_rgb(0xff, 0x9a, 0x80),
            ),
        };
        ui.label(RichText::new(text).color(color));
        for h in &e.held {
            ui.label(
                RichText::new(format!("• {} · Nv {}", location_label(h.location), h.level))
                    .color(MUTE),
            );
        }
        for i in info {
            // Regalos, intercambios y encuentros fijos no tienen probabilidad (0) y
            // los intercambios tampoco nivel.
            let mut text = method_label(i.method).to_owned();
            if i.max_level > 0 {
                text += &if i.min_level == i.max_level {
                    format!(" · Nv {}", i.min_level)
                } else {
                    format!(" · Nv {}–{}", i.min_level, i.max_level)
                };
            }
            if i.chance > 0 {
                text += &format!(" · {} %", i.chance);
            }
            ui.label(RichText::new(text).color(MUTE));
        }
        if let Some(v) = only_in {
            ui.label(
                RichText::new(format!(
                    "Aquí solo aparece en Pokémon {}.",
                    version_label(v)
                ))
                .color(MUTE),
            );
        }
    });
}

fn key_text(k: Option<egui::Key>) -> String {
    k.map_or_else(|| "—".to_owned(), |k| k.name().to_owned())
}

/// Resumen de teclas para mostrar bajo la pantalla.
fn controls_hint(c: &controls::Controls) -> String {
    let b = &c.bindings;
    let k = |a| key_text(b.key(a));
    let mut s = format!(
        "{}/{}/{}/{}: moverse · {}: A · {}: B · {}: Start · {}: Select · {}: avance rápido",
        k(Action::Up),
        k(Action::Down),
        k(Action::Left),
        k(Action::Right),
        k(Action::A),
        k(Action::B),
        k(Action::Start),
        k(Action::Select),
        k(Action::FastForward)
    );
    if let Some(name) = c.gamepad_name() {
        s.push_str(&format!(" · Mando: {name}"));
    }
    s
}

impl TrackerApp {
    /// Ventana para cambiar el reloj de Oro / Plata / Cristal.
    pub(crate) fn clock_window(&mut self, ctx: &egui::Context) {
        let (Some((mut day, mut hour, mut minute)), Some(emu)) =
            (self.play.clock, &mut self.play.emu)
        else {
            return;
        };
        let now = emu.game_clock();
        let mut close = false;
        let mut result = None;
        let resp = egui::Modal::new(egui::Id::unique("reloj")).show(ctx, |ui| {
            ui.set_width(360.0);
            pixel_text_plain(ui, "RELOJ", 16.0, ACCENT);
            ui.label(
                RichText::new(match now {
                    Some((d, h, m)) => format!("Ahora en el juego: {} {h:02}:{m:02}", WEEKDAYS[usize::from(d)]),
                    None => "Carga tu partida para poder cambiar la hora.".to_owned(),
                })
                .color(MUTE),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (i, name) in WEEKDAYS.iter().enumerate() {
                    ui.selectable_value(&mut day, i as u8, *name);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Hora");
                ui.add(egui::DragValue::new(&mut hour).range(0..=23).custom_formatter(|v, _| format!("{v:02}")));
                ui.label(":");
                ui.add(egui::DragValue::new(&mut minute).range(0..=59).custom_formatter(|v, _| format!("{v:02}")));
                if ui.button("Hora del PC").clicked() {
                    (day, hour, minute) = local_time();
                }
            });
            ui.horizontal(|ui| {
                // A mitad de cada franja, para que dure un buen rato.
                for (name, h) in [("Mañana 7:00", 7), ("Día 12:00", 12), ("Noche 20:00", 20)] {
                    if ui.button(name).clicked() {
                        (hour, minute) = (h, 0);
                    }
                }
            });
            ui.label(
                RichText::new(
                    "Mañana: 4:00–9:59 · Día: 10:00–17:59 · Noche: 18:00–3:59.                      Se guarda en tu partida al momento.",
                )
                .color(MUTE)
                .small(),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(now.is_some(), egui::Button::new("Aplicar")).clicked() {
                    result = Some(emu.set_game_clock(day, hour, minute));
                    close = true;
                }
                if ui.button("Cancelar").clicked() {
                    close = true;
                }
            });
        });
        self.play.clock = (!close && !resp.should_close()).then_some((day, hour, minute));
        if let Some(r) = result {
            self.play.error = r.err();
        }
    }

    /// Ventana de configuración de controles.
    pub(crate) fn controls_window(&mut self, ctx: &egui::Context) {
        if !self.play.show_controls {
            return;
        }
        let capturing = self.controls.capture;
        if capturing.is_some() {
            ctx.request_repaint(); // seguir leyendo el mando mientras se espera
        }
        let resp = egui::Modal::new(egui::Id::unique("controles")).show(ctx, |ui| {
            ui.set_width(520.0);
            pixel_text_plain(ui, "CONTROLES", 16.0, ACCENT);
            ui.label(
                RichText::new(match self.controls.gamepad_name() {
                    Some(n) => format!("Mando conectado: {n}"),
                    None if self.controls.has_gamepad_support() => {
                        "No hay mando conectado. Conéctalo cuando quieras: se detecta solo.".to_owned()
                    }
                    None => "No se pudo iniciar el soporte de mandos en este equipo.".to_owned(),
                })
                .color(MUTE),
            );
            ui.add_space(8.0);
            egui::Grid::new("binds")
                .num_columns(3)
                .spacing([16.0, 6.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.label(RichText::new("Botón").strong());
                    ui.label(RichText::new("Teclado").strong());
                    ui.label(RichText::new("Mando").strong());
                    ui.end_row();
                    for a in Action::ALL {
                        ui.label(a.label());
                        let key = if capturing == Some(Capture::Key(a)) {
                            "Pulsa una tecla… (Esc: cancelar)".to_owned()
                        } else {
                            key_text(self.controls.bindings.key(a))
                        };
                        if ui.add_sized([170.0, 26.0], egui::Button::new(key)).clicked() {
                            self.controls.capture = Some(Capture::Key(a));
                        }
                        let pad = if capturing == Some(Capture::Pad(a)) {
                            "Pulsa un botón… (Esc: cancelar)".to_owned()
                        } else {
                            self.controls
                                .bindings
                                .pad(a)
                                .map_or("—", controls::pad_button_label)
                                .to_owned()
                        };
                        if ui.add_sized([190.0, 26.0], egui::Button::new(pad)).clicked() {
                            self.controls.capture = Some(Capture::Pad(a));
                        }
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Velocidad del avance rápido:");
                for v in controls::FF_SPEEDS {
                    ui.selectable_value(&mut self.controls.bindings.ff_speed, v, format!("×{v}"));
                }
            });
            ui.label(
                RichText::new(
                    "Haz clic en una tecla o botón y pulsa el nuevo. Si ya lo usaba otra acción, se le quita. \
                     La palanca izquierda del mando también mueve la cruceta.",
                )
                .color(MUTE)
                .small(),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Restablecer").clicked() {
                    let speed = self.controls.bindings.ff_speed;
                    self.controls.bindings = controls::Bindings::default();
                    self.controls.bindings.ff_speed = speed;
                    self.controls.capture = None;
                }
                if ui.button("Listo").clicked() {
                    self.play.show_controls = false;
                    self.controls.capture = None;
                }
            });
        });
        // Esc o clic fuera cierra, salvo cuando Esc cancela una asignación.
        if resp.should_close() && capturing.is_none() {
            self.play.show_controls = false;
        }
    }
}

/// Marcas sobre la pantalla del juego: ★ árbol raro, • árbol bueno, y un
/// recuadro en la casilla de enfrente. El jugador ocupa la casilla (4, 4) de
/// las 10×9 de 16 px que se ven.
fn tree_marks(
    p: &egui::Painter,
    rect: Rect,
    scale: f32,
    id: u16,
    (px, py, dir): (u8, u8, u8),
    shift: egui::Vec2,
) {
    let cell = 16.0 * scale;
    let (fx, fy) = trees::facing_offset(dir);
    let still = shift == egui::Vec2::ZERO;
    // Una casilla de más por cada lado para cubrir el borde mientras se camina.
    for row in -1..10i16 {
        for col in -1..11i16 {
            let (x, y) = (i16::from(px) + col - 4, i16::from(py) + row - 4);
            let (Ok(x), Ok(y)) = (u8::try_from(x), u8::try_from(y)) else {
                continue;
            };
            let r = Rect::from_min_size(
                rect.min + vec2(col as f32, row as f32) * cell + shift * scale,
                vec2(cell, cell),
            );
            if still && (col - 4, row - 4) == (i16::from(fx), i16::from(fy)) {
                p.rect_stroke(
                    r.shrink(1.0),
                    2,
                    Stroke::new(2.0, Color32::WHITE),
                    egui::StrokeKind::Inside,
                );
            }
            match trees::tree_kind(x, y, id) {
                TreeKind::Rare => {
                    let font = FontId::proportional(cell * 0.6);
                    p.text(
                        r.center() + vec2(1.0, 1.0),
                        Align2::CENTER_CENTER,
                        icon::STAR,
                        font.clone(),
                        Color32::BLACK,
                    );
                    p.text(r.center(), Align2::CENTER_CENTER, icon::STAR, font, ACCENT);
                }
                TreeKind::Good => {
                    p.circle_filled(r.center(), cell * 0.09, Color32::from_white_alpha(170));
                }
                TreeKind::Bad => {}
            }
        }
    }
}

/// Explicación de los árboles raros y qué es el árbol de enfrente.
fn tree_help(ui: &mut egui::Ui, id: u16, tile: Option<(u8, u8, u8)>) {
    ui.label(
        RichText::new(format!(
            "Depende de tu ID (termina en {}). En pantalla: ★ árbol raro (80 % de que salga un              Pokémon), • bueno (50 %), sin marca 10 %. Solo cuentan las casillas con árbol.",
            id % 10
        ))
        .color(MUTE)
        .small(),
    );
    if let Some((x, y, dir)) = tile {
        let (dx, dy) = trees::facing_offset(dir);
        let (x, y) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
        let text = match trees::tree_kind(x, y, id) {
            TreeKind::Rare => "Lo de enfrente: ★ árbol raro",
            TreeKind::Good => "Lo de enfrente: árbol bueno",
            TreeKind::Bad => "Lo de enfrente: árbol normal",
        };
        ui.label(RichText::new(text).color(ACCENT).small());
    }
}

/// Día de la semana (0 = domingo), hora y minuto locales del PC.
fn local_time() -> (u8, u8, u8) {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime([u16; 8]);
        #[link(name = "kernel32")]
        extern "system" {
            fn GetLocalTime(t: *mut SystemTime);
        }
        let mut t = SystemTime([0; 8]);
        // SAFETY: GetLocalTime only fills the 16-byte SYSTEMTIME we pass.
        unsafe { GetLocalTime(&mut t) };
        // wYear, wMonth, wDayOfWeek (0 = domingo), wDay, wHour, wMinute…
        (t.0[2] as u8, t.0[4] as u8, t.0[5] as u8)
    }
    #[cfg(not(windows))]
    {
        // shortcut: UTC outside Windows (the app ships for Windows); use the local zone if ported.
        let s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // 1970-01-01 was a Thursday (4).
        (
            ((s / 86_400 + 4) % 7) as u8,
            (s / 3600 % 24) as u8,
            (s / 60 % 60) as u8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dex_core::gen1::test_support::SaveBuilder;

    fn save(b: SaveBuilder) -> TrackedSave {
        dex_core::parse(&b.build()).unwrap()
    }

    #[test]
    fn one_catch_is_announced() {
        let prev = save(SaveBuilder::new().party(&[(25, 5)]));
        let now = save(SaveBuilder::new().party(&[(25, 5), (16, 3)]));
        let msgs = new_catches(&prev, &now);
        assert_eq!(msgs.len(), 1);
        assert!(msgs[0].contains("Pidgey"), "{msgs:?}");
    }

    #[test]
    fn loading_a_save_is_not_a_catch() {
        let prev = save(SaveBuilder::new());
        let now = save(SaveBuilder::new().party(&[(25, 5), (16, 3), (19, 2)]));
        assert!(new_catches(&prev, &now).is_empty());
    }
}
