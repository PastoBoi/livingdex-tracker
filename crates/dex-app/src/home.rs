//! Pantalla "Inicio": eliges el juego. Solo se puede jugar lo que está en la
//! carpeta de ROMs elegida en la app; cada ROM se reconoce por su cabecera.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::slots::{self, Slot};
use eframe::egui::{
    self, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke,
};

use crate::{icon, progress_bar, TrackerApp, View, ACCENT, CARD, INK, LINE, MUTE, SHADOW, WARN};

pub struct Game {
    pub name: &'static str,
    /// Comienzo del título de la cabecera (0x134), como lo deja el juego.
    header: &'static str,
    /// Pokémon de la portada, para el icono de la tarjeta.
    pub mascot: u16,
    /// Se puede jugar con seguimiento en vivo.
    playable: bool,
    banner: Color32,
}

pub struct Generation {
    name: &'static str,
    region: &'static str,
    games: &'static [Game],
}

const fn game(
    name: &'static str,
    header: &'static str,
    mascot: u16,
    playable: bool,
    rgb: [u8; 3],
) -> Game {
    Game {
        name,
        header,
        mascot,
        playable,
        banner: Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
    }
}

/// Juegos por generación. Añadir una generación = añadir una entrada aquí.
pub const GENERATIONS: &[Generation] = &[
    Generation {
        name: "Gen 1",
        region: "Kanto",
        games: &[
            game("Rojo", "POKEMON RED", 6, true, [0x5a, 0x1a, 0x10]),
            game("Azul", "POKEMON BLUE", 9, true, [0x16, 0x29, 0x5a]),
            game("Amarillo", "POKEMON YELLOW", 25, true, [0x4a, 0x42, 0x10]),
        ],
    },
    Generation {
        name: "Gen 2",
        region: "Johto",
        games: &[
            game("Oro", "POKEMON_GLD", 250, true, [0x4a, 0x3a, 0x10]),
            game("Plata", "POKEMON_SLV", 249, true, [0x3a, 0x3a, 0x46]),
            game("Cristal", "PM_CRYSTAL", 245, true, [0x10, 0x3a, 0x46]),
        ],
    },
];

pub fn mascots() -> impl Iterator<Item = u16> {
    GENERATIONS
        .iter()
        .flat_map(|g| g.games.iter().map(|x| x.mascot))
}

pub struct Found {
    pub rom: PathBuf,
    /// Partidas de la app para este juego (vacío si aún no se puede jugar).
    pub slots: Vec<Slot>,
}

#[derive(Default)]
pub struct HomeState {
    pub dir: Option<PathBuf>,
    /// `[generación][juego]`, lo encontrado en la carpeta.
    found: Vec<Vec<Option<Found>>>,
    gen: usize,
    game: usize,
    pub notice: Option<String>,
    /// Partida elegida por ROM (si no, la última usada).
    chosen: HashMap<PathBuf, String>,
    /// Selector de partida desplegado.
    slots_open: bool,
    /// .sav ofrecidos para importar (selector en modo "Importar").
    importing: Option<Vec<PathBuf>>,
    confirm_delete: Option<PathBuf>,
}

impl HomeState {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self {
            dir,
            ..Default::default()
        }
    }

    pub fn rescan(&mut self) {
        self.found = match &self.dir {
            Some(d) => scan(d, crate::play::saves_dir().as_deref()),
            None => Vec::new(),
        };
    }

    fn found(&self, gen: usize, game: usize) -> Option<&Found> {
        self.found.get(gen)?.get(game)?.as_ref()
    }

    /// La partida elegida del juego, o la última usada.
    fn slot(&self, gen: usize, game: usize) -> Option<&Slot> {
        let f = self.found(gen, game)?;
        let name = self.chosen.get(&f.rom);
        f.slots
            .iter()
            .find(|s| Some(&s.name) == name)
            .or(f.slots.first())
    }

    fn count(&self) -> usize {
        self.found.iter().flatten().flatten().count()
    }
}

pub fn is_rom(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "gb" | "gbc" | "sgb"))
}

/// Título de la cabecera (0x134..0x144) hasta el primer byte no imprimible.
fn rom_title(rom: &[u8]) -> String {
    rom.get(0x134..0x144)
        .unwrap_or_default()
        .iter()
        .take_while(|b| (0x20..0x7f).contains(*b))
        .map(|&b| b as char)
        .collect()
}

/// (generación, juego). Prefijo: en Game Boy Color el código de fabricante va pegado al título.
fn identify(title: &str) -> Option<(usize, usize)> {
    GENERATIONS.iter().enumerate().find_map(|(g, gen)| {
        gen.games
            .iter()
            .position(|x| title.starts_with(x.header))
            .map(|i| (g, i))
    })
}

/// Busca ROMs en `dir` (sin subcarpetas). Si hay dos del mismo juego, gana la
/// primera por nombre. Las partidas son las de la app (ver `slots`).
fn scan(dir: &Path, saves_dir: Option<&Path>) -> Vec<Vec<Option<Found>>> {
    let mut found: Vec<Vec<Option<Found>>> = GENERATIONS
        .iter()
        .map(|g| g.games.iter().map(|_| None).collect())
        .collect();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    let mut roms: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| is_rom(p))
        .collect();
    roms.sort();
    for rom in roms {
        let mut header = Vec::with_capacity(0x150);
        let Ok(file) = std::fs::File::open(&rom) else {
            continue;
        };
        if file.take(0x150).read_to_end(&mut header).is_err() {
            continue;
        }
        let Some((g, i)) = identify(&rom_title(&header)) else {
            continue;
        };
        if found[g][i].is_some() {
            continue;
        }
        let slots = match saves_dir {
            Some(d) if GENERATIONS[g].games[i].playable => slots::list(d, &rom).unwrap_or_default(),
            _ => Vec::new(),
        };
        found[g][i] = Some(Found { rom, slots });
    }
    found
}

enum SlotAction {
    Toggle,
    Choose(String),
    New,
    StartImport,
    Back,
    ImportOther,
    Import(PathBuf),
    AskDelete(PathBuf),
    CancelDelete,
    Delete(PathBuf),
}

fn slot_name(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn slot_label(s: &Slot) -> String {
    match &s.save {
        Some(t) => format!(
            "{} · {} · {} h · {}/{}",
            s.name,
            t.trainer,
            t.play_time.hours,
            t.summary().held,
            t.entries.len()
        ),
        None => format!("{} · partida nueva", s.name),
    }
}

/// Fila del selector de partida: (clic, clic en la papelera). `trash`:
/// `Some` muestra la papelera (y `Some(texto)` no vacío, una nota a la derecha).
fn menu_row(
    ui: &mut egui::Ui,
    w: f32,
    glyph: &str,
    color: Color32,
    text: &str,
    trash: Option<&str>,
) -> (bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, 0, Color32::from_gray(0x33));
    }
    p.text(
        rect.left_center() + vec2(12.0, 0.0),
        Align2::LEFT_CENTER,
        glyph,
        FontId::proportional(15.0),
        color,
    );
    p.text(
        rect.left_center() + vec2(36.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.0),
        INK,
    );
    let mut on_trash = false;
    match trash {
        Some("") => {
            let t = Rect::from_center_size(rect.right_center() - vec2(20.0, 0.0), vec2(26.0, 24.0));
            let hot = resp.hover_pos().is_some_and(|pos| t.contains(pos));
            if hot {
                p.rect_filled(t, 4, Color32::from_rgb(0x3a, 0x20, 0x20));
            }
            let c = if hot {
                crate::RED
            } else {
                Color32::from_gray(0x88)
            };
            p.text(
                t.center(),
                Align2::CENTER_CENTER,
                icon::TRASH,
                FontId::proportional(15.0),
                c,
            );
            on_trash = hot && resp.clicked();
        }
        Some(note) => {
            p.text(
                rect.right_center() - vec2(12.0, 0.0),
                Align2::RIGHT_CENTER,
                note,
                FontId::proportional(11.0),
                GREEN_FG,
            );
        }
        None => {}
    }
    p.hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0, Color32::from_gray(0x33)),
    );
    let clicked = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked();
    (clicked && !on_trash, on_trash)
}

const GREEN_BG: Color32 = Color32::from_rgb(0x1d, 0x4a, 0x2e);
const GREEN_FG: Color32 = Color32::from_rgb(0x7f, 0xe0, 0xa3);
const AMBER_BG: Color32 = Color32::from_rgb(0x4a, 0x3a, 0x10);
const AMBER_FG: Color32 = Color32::from_rgb(0xf0, 0xc9, 0x4a);

impl TrackerApp {
    pub(crate) fn go_home(&mut self) {
        self.view = View::Home;
        self.home.rescan();
    }

    fn pick_rom_dir(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title("Carpeta de ROMs");
        if let Some(d) = &self.home.dir {
            dialog = dialog.set_directory(d);
        }
        if let Some(d) = dialog.pick_folder() {
            self.home.dir = Some(d);
            self.home.notice = None;
            self.home.rescan();
        }
    }

    fn launch(&mut self) {
        let h = &self.home;
        if !GENERATIONS[h.gen].games[h.game].playable {
            return;
        }
        let (Some(f), Some(slot)) = (h.found(h.gen, h.game), h.slot(h.gen, h.game)) else {
            return;
        };
        let (rom, save) = (f.rom.clone(), slot.path.clone());
        if self
            .play
            .emu
            .as_ref()
            .is_none_or(|e| e.rom_path != rom || e.save_copy != save)
        {
            slots::pull_original(&rom, &save);
            slots::touch(&save);
            self.open_rom(rom, save);
        }
        self.home.slots_open = false;
        self.view = View::Play;
    }

    pub(crate) fn home_view(&mut self, ui: &mut egui::Ui, take_input: bool) {
        if take_input && !self.home.slots_open {
            let t = ui.ctx().input(|i| self.controls.read(i)).tapped;
            let gens = GENERATIONS.len();
            let n = GENERATIONS[self.home.gen].games.len();
            if t.right {
                self.home.game = (self.home.game + 1) % n;
            }
            if t.left {
                self.home.game = (self.home.game + n - 1) % n;
            }
            if t.down || t.up {
                self.home.gen = (self.home.gen + if t.down { 1 } else { gens - 1 }) % gens;
                self.home.game = 0;
            }
            if t.a || t.start {
                self.launch();
            }
        }

        egui::Panel::bottom("carpeta")
            .frame(
                egui::Frame::new()
                    .fill(CARD)
                    .inner_margin(egui::Margin::symmetric(14, 10)),
            )
            .show(ui, |ui| self.folder_bar(ui));
        egui::Panel::left("generaciones")
            .resizable(false)
            .exact_size(160.0)
            .frame(egui::Frame::new().inner_margin(10))
            .show(ui, |ui| self.gen_list(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(16))
            .show(ui, |ui| self.game_cards(ui));
    }

    fn gen_list(&mut self, ui: &mut egui::Ui) {
        for (g, gen) in GENERATIONS.iter().enumerate() {
            let playable = gen.games.iter().filter(|x| x.playable).count();
            let found = (0..gen.games.len())
                .filter(|&i| gen.games[i].playable && self.home.found(g, i).is_some())
                .count();
            let status = if playable == 0 {
                "Próximamente".to_owned()
            } else {
                format!("{found} de {}", gen.games.len())
            };
            let (rect, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
            let sel = g == self.home.gen;
            let p = ui.painter();
            if sel || resp.hovered() {
                p.rect_filled(rect, 7, Color32::from_gray(0x33));
            }
            if sel {
                p.rect_stroke(rect, 7, Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
            }
            p.text(
                rect.left_top() + vec2(10.0, 7.0),
                Align2::LEFT_TOP,
                gen.name,
                FontId::proportional(15.0),
                INK,
            );
            p.text(
                rect.left_bottom() + vec2(10.0, -7.0),
                Align2::LEFT_BOTTOM,
                gen.region,
                FontId::proportional(11.0),
                MUTE,
            );
            p.text(
                rect.right_center() - vec2(10.0, 0.0),
                Align2::RIGHT_CENTER,
                status,
                FontId::proportional(11.0),
                MUTE,
            );
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.home.gen = g;
                self.home.game = 0;
            }
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new("Gen 3+ más adelante")
                .color(Color32::from_gray(0x66))
                .small(),
        );
    }

    fn game_cards(&mut self, ui: &mut egui::Ui) {
        let gen = &GENERATIONS[self.home.gen];
        ui.label(RichText::new(format!("{} · {}", gen.name, gen.region)).color(MUTE));
        ui.add_space(14.0);

        let n = gen.games.len() as f32;
        let gap = 14.0;
        let w = ((ui.available_width() - gap * (n - 1.0)) / n).min(240.0);
        let time = ui.input(|i| i.time) as f32;
        let mut clicked = None;
        let mut launch = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (i, game) in gen.games.iter().enumerate() {
                let found = self.home.found(self.home.gen, i).is_some();
                let ready = found && game.playable;
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 168.0), Sense::click());
                let sel = i == self.home.game;
                let lift = if sel {
                    6.0
                } else if resp.hovered() {
                    4.0
                } else {
                    0.0
                };
                let r = rect.translate(vec2(0.0, -lift));
                let p = ui.painter();
                let border = if sel {
                    ACCENT
                } else if resp.hovered() {
                    Color32::from_gray(0x77)
                } else {
                    LINE
                };
                p.rect_filled(r, 10, CARD);
                p.rect_stroke(r, 10, Stroke::new(2.0, border), egui::StrokeKind::Inside);
                let banner =
                    Rect::from_min_size(r.min + vec2(10.0, 10.0), vec2(r.width() - 20.0, 112.0));
                p.rect_filled(
                    banner,
                    7,
                    if ready {
                        game.banner
                    } else {
                        Color32::from_gray(0x3a)
                    },
                );
                if let Some(s) = self.sprites.get(game.mascot) {
                    let bob = if sel { (time * 7.0).sin() * 3.0 } else { 0.0 };
                    let img =
                        Rect::from_center_size(banner.center() + vec2(0.0, bob), vec2(96.0, 96.0));
                    let tint = if ready {
                        Color32::WHITE
                    } else {
                        Color32::from_gray(0x70)
                    };
                    egui::Image::new(&s.color).tint(tint).paint_at(ui, img);
                }
                let y = banner.bottom() + 20.0;
                let name_color = if ready { INK } else { MUTE };
                p.text(
                    egui::pos2(r.left() + 12.0, y),
                    Align2::LEFT_CENTER,
                    game.name,
                    FontId::proportional(15.0),
                    name_color,
                );
                let (label, bg, fg) = match (game.playable, found) {
                    (false, _) => ("Próximamente", AMBER_BG, AMBER_FG),
                    (true, true) => ("Disponible", GREEN_BG, GREEN_FG),
                    (true, false) => ("No está", Color32::from_gray(0x3a), WARN),
                };
                let galley = p.layout_no_wrap(label.into(), FontId::proportional(11.0), fg);
                let pill = Rect::from_min_size(
                    egui::pos2(r.right() - 12.0 - galley.size().x - 16.0, y - 9.0),
                    vec2(galley.size().x + 16.0, 18.0),
                );
                p.rect_filled(pill, 9, bg);
                p.galley(pill.center() - galley.size() / 2.0, galley, fg);
                launch |= resp.double_clicked();
                if resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    clicked = Some(i);
                }
            }
        });
        if let Some(i) = clicked {
            if i != self.home.game {
                self.close_slots();
            }
            self.home.game = i;
        }
        if launch {
            self.launch();
        }
        ui.ctx().request_repaint(); // animación de la tarjeta elegida

        ui.add_space(18.0);
        self.detail(ui);
        if let Some(n) = &self.home.notice {
            ui.add_space(8.0);
            crate::aviso(ui, n);
        }
    }

    fn close_slots(&mut self) {
        self.home.slots_open = false;
        self.home.importing = None;
        self.home.confirm_delete = None;
    }

    fn detail(&mut self, ui: &mut egui::Ui) {
        let (g, i) = (self.home.gen, self.home.game);
        let game = &GENERATIONS[g].games[i];
        let found = self.home.found(g, i);
        let ready = found.is_some() && game.playable;
        let line = match (game.playable, found) {
            (false, _) if g > 0 => {
                format!("La {} llegará en una próxima versión.", GENERATIONS[g].name)
            }
            (false, Some(_)) => {
                "Está en tu carpeta, pero aún no se puede jugar con seguimiento en vivo.".into()
            }
            (false, None) => "Aún no se puede jugar con seguimiento en vivo.".into(),
            (true, None) if self.home.dir.is_none() => "Elige primero tu carpeta de ROMs.".into(),
            (true, None) => format!("Pon la ROM de Pokémon {} en tu carpeta de ROMs.", game.name),
            (true, Some(_)) => String::new(),
        };
        let summary = self
            .home
            .slot(g, i)
            .and_then(|s| s.save.as_ref())
            .map(|s| s.summary());
        let mut action = None;
        let mut play = false;
        egui::Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, LINE))
            .corner_radius(8)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let text_w = (ui.available_width() - 190.0).max(120.0);
                    ui.vertical(|ui| {
                        ui.set_width(text_w);
                        ui.label(
                            RichText::new(format!("Pokémon {}", game.name))
                                .size(16.0)
                                .color(INK),
                        );
                        if ready {
                            ui.add_space(4.0);
                            ui.label(RichText::new("Partida").color(MUTE).small());
                            action = self.slot_picker(ui, text_w);
                        } else {
                            ui.label(RichText::new(line).color(MUTE));
                        }
                        if let Some(m) = summary.filter(|_| ready) {
                            ui.add_space(6.0);
                            let (bar, _) =
                                ui.allocate_exact_size(vec2(text_w, 8.0), Sense::hover());
                            progress_bar(ui.painter(), bar, m.held, m.registered, m.total);
                            ui.label(
                                RichText::new(format!("{} / {} en tu Pokédex", m.held, m.total))
                                    .color(MUTE)
                                    .small(),
                            );
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        ui.add_space(0.0);
                        play = play_button(ui, ready);
                    });
                });
            });
        if let Some(a) = action {
            self.slot_action(a);
        }
        if play {
            self.launch();
        }
    }

    /// Selector de partida (se despliega dentro del panel, como en el boceto).
    fn slot_picker(&self, ui: &mut egui::Ui, w: f32) -> Option<SlotAction> {
        let h = &self.home;
        let (g, i) = (h.gen, h.game);
        let f = h.found(g, i)?;
        let chosen = h.slot(g, i);
        let mut action = None;

        let (rect, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(rect, 7, Color32::from_gray(0x33));
        let border = if resp.hovered() || h.slots_open {
            ACCENT
        } else {
            Color32::from_gray(0x66)
        };
        p.rect_stroke(rect, 7, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        p.text(
            rect.left_center() + vec2(10.0, 0.0),
            Align2::LEFT_CENTER,
            icon::SAVE,
            FontId::proportional(16.0),
            ACCENT,
        );
        let label = chosen.map_or_else(|| "—".to_owned(), slot_label);
        p.text(
            rect.left_center() + vec2(34.0, 0.0),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.0),
            INK,
        );
        let caret = if h.slots_open {
            icon::CARET_UP
        } else {
            icon::CARET_DOWN
        };
        p.text(
            rect.right_center() - vec2(10.0, 0.0),
            Align2::RIGHT_CENTER,
            caret,
            FontId::proportional(14.0),
            MUTE,
        );
        if resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            action = Some(SlotAction::Toggle);
        }
        if !h.slots_open {
            return action;
        }

        ui.add_space(4.0);
        egui::Frame::new()
            .fill(Color32::from_gray(0x1c))
            .stroke(Stroke::new(1.0, Color32::from_gray(0x55)))
            .corner_radius(8)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if let Some(files) = &h.importing {
                    if menu_row(
                        ui,
                        w,
                        icon::BACK,
                        MUTE,
                        "Volver · se copia el .sav, el original no se toca",
                        None,
                    )
                    .0
                    {
                        action = Some(SlotAction::Back);
                    }
                    for file in files {
                        let same = slots::matches_rom(&f.rom, file);
                        let color = if same { crate::OK } else { MUTE };
                        let hint = same.then_some("mismo nombre que la ROM");
                        if menu_row(ui, w, icon::FILE, color, &crate::file_name(file), hint).0 {
                            action = Some(SlotAction::Import(file.clone()));
                        }
                    }
                    if files.is_empty() {
                        menu_row(
                            ui,
                            w,
                            icon::FILE,
                            MUTE,
                            "No hay .sav en tu carpeta de ROMs",
                            None,
                        );
                    }
                    if menu_row(ui, w, icon::FOLDER, ACCENT, "Buscar en otra carpeta…", None).0 {
                        action = Some(SlotAction::ImportOther);
                    }
                    return;
                }
                let deletable = f.slots.len() > 1;
                for s in &f.slots {
                    let on = chosen.is_some_and(|c| c.path == s.path);
                    let color = if on { ACCENT } else { MUTE };
                    let (clicked, trash) = menu_row(
                        ui,
                        w,
                        icon::SAVE,
                        color,
                        &slot_label(s),
                        deletable.then_some(""),
                    );
                    if trash {
                        action = Some(SlotAction::AskDelete(s.path.clone()));
                    } else if clicked {
                        action = Some(SlotAction::Choose(s.name.clone()));
                    }
                }
                if menu_row(ui, w, icon::PLUS, ACCENT, "Nueva partida", None).0 {
                    action = Some(SlotAction::New);
                }
                if menu_row(ui, w, icon::IMPORT, ACCENT, "Importar .sav…", None).0 {
                    action = Some(SlotAction::StartImport);
                }
            });
        if let Some(p) = &h.confirm_delete {
            let name = p.file_stem().unwrap_or_default().to_string_lossy();
            crate::aviso(
                ui,
                &format!(
                    "¿Borrar la partida «{name}»? No se puede deshacer. Tus .sav originales no se tocan."
                ),
            );
            ui.horizontal(|ui| {
                if ui
                    .button(RichText::new(format!("{} Borrar", icon::TRASH)).color(crate::RED))
                    .clicked()
                {
                    action = Some(SlotAction::Delete(p.clone()));
                }
                if ui.button("Cancelar").clicked() {
                    action = Some(SlotAction::CancelDelete);
                }
            });
        }
        action
    }

    fn slot_action(&mut self, action: SlotAction) {
        let (g, i) = (self.home.gen, self.home.game);
        let Some(rom) = self.home.found(g, i).map(|f| f.rom.clone()) else {
            return;
        };
        let Some(saves_dir) = crate::play::saves_dir() else {
            self.home.notice = Some("No se encontró la carpeta de datos de la app.".into());
            return;
        };
        let choose = |home: &mut HomeState, name: String| {
            home.chosen.insert(rom.clone(), name);
        };
        match action {
            SlotAction::Toggle => {
                let open = !self.home.slots_open;
                self.close_slots();
                self.home.slots_open = open;
            }
            SlotAction::Choose(name) => {
                choose(&mut self.home, name);
                self.close_slots();
            }
            SlotAction::New => {
                let name = slots::new_name(self.home.found(g, i).map_or(&[][..], |f| &f.slots));
                match slots::create(&saves_dir, &rom, &name, &[]) {
                    Ok(p) => {
                        self.home.rescan();
                        choose(&mut self.home, slot_name(&p));
                        self.close_slots();
                    }
                    Err(e) => self.home.notice = Some(format!("No se pudo crear la partida: {e}")),
                }
            }
            SlotAction::StartImport => {
                let dir = self.home.dir.clone().unwrap_or_default();
                self.home.importing = Some(slots::importable(&dir, &rom));
            }
            SlotAction::Back => self.home.importing = None,
            SlotAction::ImportOther => {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Partida de Game Boy", &["sav"])
                    .pick_file()
                {
                    self.slot_action(SlotAction::Import(p));
                }
            }
            SlotAction::Import(file) => {
                // Se valida antes de copiar: un .sav que el juego rechazaría no sirve.
                let gen = self.home.gen as u8 + 1; // GENERATIONS va en orden: Gen 1, Gen 2…
                let checked = dex_core::load(&file)
                    .map_err(|e| crate::error_text(&e))
                    .and_then(|t| match t.generation == gen {
                        true => std::fs::read(&file).map_err(|e| e.to_string()),
                        false => Err(format!(
                            "Ese .sav es de un juego de Gen {}, no de este.",
                            t.generation
                        )),
                    });
                let created = checked.and_then(|bytes| {
                    slots::create(&saves_dir, &rom, &slots::import_name(&rom, &file), &bytes)
                        .map_err(|e| e.to_string())
                });
                match created {
                    Ok(p) => {
                        self.home.notice = None;
                        self.home.rescan();
                        choose(&mut self.home, slot_name(&p));
                        self.close_slots();
                    }
                    Err(e) => {
                        self.home.notice = Some(format!(
                            "No se pudo importar «{}»: {e}",
                            crate::file_name(&file)
                        ));
                    }
                }
            }
            SlotAction::AskDelete(p) => self.home.confirm_delete = Some(p),
            SlotAction::CancelDelete => self.home.confirm_delete = None,
            SlotAction::Delete(p) => {
                // Si se está jugando esa partida, se cierra antes (al cerrar se guarda).
                if self.play.emu.as_ref().is_some_and(|e| e.save_copy == p) {
                    self.play.emu = None;
                    self.play.live = None;
                }
                if let Err(e) = std::fs::remove_file(&p) {
                    self.home.notice = Some(format!("No se pudo borrar la partida: {e}"));
                }
                let _ = std::fs::remove_file(p.with_extension("rtc")); // reloj de Gen 2, si hay

                self.home.chosen.remove(&rom);
                self.home.rescan();
                self.home.confirm_delete = None;
            }
        }
    }

    fn folder_bar(&mut self, ui: &mut egui::Ui) {
        let mut pick = false;
        let mut sav = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new(icon::FOLDER).size(18.0).color(MUTE));
            ui.vertical(|ui| {
                ui.label(RichText::new("Carpeta de ROMs").color(MUTE).small());
                let path = match &self.home.dir {
                    Some(d) => {
                        let n = self.home.count();
                        let s = if n == 1 {
                            "juego encontrado"
                        } else {
                            "juegos encontrados"
                        };
                        format!("{} · {n} {s}", d.display())
                    }
                    None => "Sin elegir".into(),
                };
                ui.label(RichText::new(path).monospace().color(INK));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let link = ui.add(
                    egui::Label::new(RichText::new("Solo ver un .sav →").color(MUTE))
                        .sense(Sense::click()),
                );
                sav = link
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked();
                ui.add_space(10.0);
                let label = if self.home.dir.is_some() {
                    "Cambiar carpeta"
                } else {
                    "Elegir carpeta"
                };
                pick = folder_button(ui, label);
            });
        });
        if pick {
            self.pick_rom_dir();
        }
        if sav {
            self.pick_file();
            if self.save.is_some() {
                self.view = View::List;
            }
        }
    }
}

/// Botón grande amarillo "Jugar", con la tecla A al lado.
fn play_button(ui: &mut egui::Ui, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(168.0, 50.0), Sense::click());
    let hover = enabled && resp.hovered();
    let r = if hover { rect } else { rect.shrink(2.0) };
    let (fill, ink, ring) = if enabled {
        (
            ACCENT,
            Color32::from_gray(0x1a),
            Color32::from_rgb(0xff, 0xf3, 0xb0),
        )
    } else {
        (
            Color32::from_gray(0x55),
            Color32::from_gray(0xaa),
            Color32::from_gray(0x77),
        )
    };
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(9), fill);
    p.rect_stroke(
        r.shrink(3.0),
        7,
        Stroke::new(2.0, ring),
        egui::StrokeKind::Inside,
    );
    p.text(
        r.center() - vec2(14.0, 0.0),
        Align2::CENTER_CENTER,
        format!("{} Jugar", icon::GAMEPAD),
        FontId::proportional(18.0),
        ink,
    );
    let key = Rect::from_center_size(egui::pos2(r.right() - 24.0, r.center().y), vec2(20.0, 18.0));
    p.rect_filled(key, 4, Color32::from_gray(0x1a));
    p.text(
        key.center(),
        Align2::CENTER_CENTER,
        "A",
        FontId::proportional(11.0),
        if enabled { ACCENT } else { MUTE },
    );
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    enabled && resp.clicked()
}

/// Botón azul sólido para elegir la carpeta de ROMs.
fn folder_button(ui: &mut egui::Ui, label: &str) -> bool {
    let text = format!("{} {label}", icon::FOLDER);
    let font = FontId::proportional(14.0);
    let w = ui
        .painter()
        .layout_no_wrap(text.clone(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(vec2(w + 28.0, 34.0), Sense::click());
    let fill = if resp.hovered() {
        Color32::from_rgb(0x3d, 0x70, 0xdc)
    } else {
        SHADOW
    };
    let p = ui.painter();
    p.rect_filled(rect, 7, fill);
    p.rect_stroke(
        rect,
        7,
        Stroke::new(1.0, Color32::from_rgb(0x6f, 0x95, 0xe8)),
        egui::StrokeKind::Inside,
    );
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        Color32::WHITE,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_rom(title: &[u8]) -> Vec<u8> {
        let mut rom = vec![0u8; 0x150];
        rom[0x134..0x134 + title.len()].copy_from_slice(title);
        rom
    }

    #[test]
    fn identifies_by_header() {
        assert_eq!(
            identify(&rom_title(&fake_rom(b"POKEMON RED"))),
            Some((0, 0))
        );
        assert_eq!(
            identify(&rom_title(&fake_rom(b"POKEMON BLUE"))),
            Some((0, 1))
        );
        assert_eq!(
            identify(&rom_title(&fake_rom(b"POKEMON YELLOW"))),
            Some((0, 2))
        );
        // Color: título + código de fabricante pegado.
        assert_eq!(
            identify(&rom_title(&fake_rom(b"PM_CRYSTALBYTE"))),
            Some((1, 2))
        );
        assert_eq!(identify(&rom_title(&fake_rom(b"TETRIS"))), None);
        assert_eq!(identify(&rom_title(&[0u8; 16])), None);
    }

    #[test]
    fn scan_finds_roms_by_header_not_name() {
        let dir = std::env::temp_dir().join(format!("livingdex-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cualquier nombre.gb"), fake_rom(b"POKEMON BLUE")).unwrap();
        std::fs::write(dir.join("otro.gbc"), fake_rom(b"TETRIS")).unwrap();
        std::fs::write(dir.join("notas.txt"), fake_rom(b"POKEMON RED")).unwrap();
        let found = scan(&dir, None);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(found[0][0].is_none(), "un .txt no es una ROM");
        let blue = found[0][1].as_ref().expect("Azul encontrado");
        assert!(blue.rom.ends_with("cualquier nombre.gb"));
        assert!(
            blue.slots.is_empty(),
            "sin carpeta de partidas no se crea ninguna"
        );
        assert_eq!(found.iter().flatten().flatten().count(), 1);
    }
}
