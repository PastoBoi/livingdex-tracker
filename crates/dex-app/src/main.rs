//! LivingDex Tracker: app de escritorio que lee partidas (.sav) y muestra tu
//! Living Dex. Estilo y textos siguen al tracker web LivingDex. Nunca escribe en
//! tus archivos de partida: la pestaña Jugar juega sobre una copia propia.

// Sin ventana de terminal en Windows (en debug se deja, para ver errores).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod controls;
mod emulator;
mod ficha;
mod home;
mod mapa;
mod play;
mod slots;
mod sprites;

use std::path::PathBuf;

use dex_core::items::{Evo, How, Item};
use dex_core::live::Version;
use dex_core::{DexEntry, Error, Location, Status, TrackedSave, Warning};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke,
};
use sprites::Sprites;

const APP_NAME: &str = "LivingDex Tracker";
const LAST_PATH_KEY: &str = "last_path";
const ROM_DIR_KEY: &str = "rom_dir";
const CONTROLS_KEY: &str = "controls";
const FILTERS_KEY: &str = "filtros";
const BOX_SIZE: usize = 20; // las cajas de Gen 1 guardan 20 Pokémon
const MAX_W: f32 = 900.0;
const CARD_W: f32 = 150.0;
const CARD_H: f32 = 194.0;
const GAP: f32 = 10.0;

// Paleta de livingdex.html (modo oscuro).
const BG: Color32 = Color32::from_rgb(0x2b, 0x2b, 0x2b);
const CARD: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
const HOVER: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);
const INK: Color32 = Color32::from_rgb(0xec, 0xec, 0xec);
const MUTE: Color32 = Color32::from_rgb(0x9d, 0x9d, 0x9d);
const LINE: Color32 = Color32::from_rgb(0x44, 0x44, 0x44);
const NAV: Color32 = Color32::BLACK;
const ACCENT: Color32 = Color32::from_rgb(0xf8, 0xd0, 0x30);
const SHADOW: Color32 = Color32::from_rgb(0x2f, 0x5f, 0xc4);
const RED: Color32 = Color32::from_rgb(0xe3, 0x35, 0x0d);
const OK: Color32 = Color32::from_rgb(0x3f, 0xb3, 0x6b);
const WARN: Color32 = Color32::from_rgb(0xe0, 0xa4, 0x00);
const BALL_TOP: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
const BALL_BOT: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);

fn main() -> eframe::Result {
    let cli_path = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([1000.0, 760.0])
            .with_min_inner_size([420.0, 400.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(TrackerApp::new(cc, cli_path)))),
    )
}

// ---------------------------------------------------------------- textos

fn status_label(s: Status) -> &'static str {
    match s {
        Status::Held => "Lo tienes",
        Status::Registered => "Registrado, no lo tienes",
        Status::Missing => "Te falta",
    }
}

fn location_label(l: Location) -> String {
    match l {
        Location::Party => "Equipo".into(),
        Location::Box(n) => format!("Caja {n}"),
        Location::DayCare => "Guardería".into(),
    }
}

fn warning_text(w: &Warning) -> String {
    match w {
        Warning::BankChecksum {
            first_box,
            last_box,
        } => format!(
            "Cajas {first_box}–{last_box}: la suma de verificación no coincide (suele pasar en \
             partidas editadas con herramientas). Las cajas se leyeron igual."
        ),
        Warning::InvalidCount(l) => {
            format!(
                "{}: cantidad de Pokémon inválida; se omitió.",
                location_label(*l)
            )
        }
        Warning::CurrentBoxOutOfRange(i) => {
            format!("El número de caja actual ({i}) está fuera de rango.")
        }
        Warning::GlitchIgnored(n) => format!("Se ignoraron {n} Pokémon glitch (MissingNo.)."),
    }
}

fn error_text(e: &Error) -> String {
    match e {
        Error::Io(e) => format!("No se pudo leer el archivo: {e}"),
        Error::TooSmall { len } => {
            format!("El archivo pesa {len} bytes; una partida de Game Boy pesa al menos 32 768.")
        }
        Error::BadChecksum { .. } => "No es una partida compatible: la suma de verificación \
             principal no coincide. Puede que no sea de Red/Blue/Yellow ni Gold/Silver/Crystal internacional, que esté \
             dañada o que nunca se haya guardado."
            .into(),
    }
}

// ---------------------------------------------------------------- estado

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Home,
    Play,
    List,
    Boxes,
    Map,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Held,
    NotHeld,
    Registered,
    Missing,
    /// Gen 2: tienes uno variocolor.
    Shiny,
    /// Puedes conseguirlo evolucionando un repetido.
    Pending,
}

impl Filter {
    // Pending al final: el índice se guarda en la configuración.
    const ALL: [Filter; 7] = [
        Filter::All,
        Filter::Held,
        Filter::NotHeld,
        Filter::Registered,
        Filter::Missing,
        Filter::Shiny,
        Filter::Pending,
    ];

    fn label(self) -> &'static str {
        match self {
            Filter::All => "Todos",
            Filter::Held => "Ya los tengo",
            Filter::NotHeld => "Me faltan",
            Filter::Registered => "Registrados sin tener",
            Filter::Missing => "Nunca registrados",
            Filter::Shiny => "Shiny",
            Filter::Pending => "Falta evolucionar",
        }
    }

    fn matches(self, e: &DexEntry) -> bool {
        let s = e.status();
        match self {
            Filter::All => true,
            Filter::Held => s == Status::Held,
            Filter::NotHeld => s != Status::Held,
            Filter::Registered => s == Status::Registered,
            Filter::Missing => s == Status::Missing,
            Filter::Shiny => e.held.iter().any(|h| h.shiny),
            Filter::Pending => e.pending_from.is_some(),
        }
    }
}

/// Filtro "Versión", como en LivingDex web.
#[derive(Clone, Copy, PartialEq, Eq)]
enum VerFilter {
    All,
    /// Se encuentra en este juego y falta en alguno de los otros de su generación.
    Only(dex_core::live::Version),
    /// Sin sitio donde capturarlo en este juego, o solo por intercambio.
    Special,
}

struct TrackerApp {
    path: Option<PathBuf>,
    save: Option<TrackedSave>,
    error: Option<String>,
    view: View,
    filter: Filter,
    search: String,
    sprites: Sprites,
    play: play::PlayState,
    home: home::HomeState,
    controls: controls::Controls,
    /// Juego elegido para "Dónde" (si no se está jugando).
    dex_version: Option<dex_core::live::Version>,
    /// Dónde está cada especie (índice dex − 1) en ese juego.
    places: Option<(dex_core::live::Version, Vec<Vec<dex_core::live::Place>>)>,
    /// Casilla elegida en Cajas.
    selected: Option<u16>,
    /// Ficha abierta.
    ficha: Option<u16>,
    ver_filter: VerFilter,
    /// Mostrar los que solo se consiguen evolucionando / criando.
    show_evo: bool,
    /// Ver todos los encuentros (si no, solo el más probable).
    all_places: bool,
    /// Por especie: si tiene sitio en cada juego de su generación.
    avail: Option<(u8, Vec<[bool; 3]>)>,
    /// Vista Mapa: región y zona elegidas, y la zona donde está el jugador.
    map_region: usize,
    map_zone: usize,
    map_here: Option<(usize, usize)>,
    /// Filtro "Región" (Gen 2): solo los que se encuentran en esa región.
    region: Option<&'static str>,
}

impl TrackerApp {
    fn new(cc: &eframe::CreationContext<'_>, cli_path: Option<PathBuf>) -> Self {
        setup_style(&cc.egui_ctx);
        let storage = cc.storage;
        let remembered = storage
            .and_then(|s| s.get_string(LAST_PATH_KEY))
            .map(PathBuf::from)
            .filter(|p| p.exists());
        let rom_dir = storage
            .and_then(|s| s.get_string(ROM_DIR_KEY))
            .map(PathBuf::from)
            .filter(|p| p.is_dir());
        let cache = eframe::storage_dir(APP_NAME).map(|d| d.join("sprites").join("gen1"));
        let mut app = Self {
            path: None,
            save: None,
            error: None,
            view: View::Home,
            filter: Filter::All,
            search: String::new(),
            sprites: Sprites::start(
                &cc.egui_ctx,
                cache,
                // La cola se toma desde el final: primero las mascotas de Inicio.
                (1..=251).rev().chain(home::mascots()).collect(),
            ),
            play: play::PlayState::default(),
            home: home::HomeState::new(rom_dir),
            dex_version: None,
            places: None,
            selected: None,
            ficha: None,
            ver_filter: VerFilter::All,
            show_evo: true,
            all_places: false,
            avail: None,
            map_region: 0,
            map_zone: 0,
            map_here: None,
            region: None,
            controls: controls::Controls::new(
                storage
                    .and_then(|s| s.get_string(CONTROLS_KEY))
                    .map_or_else(controls::Bindings::default, |c| {
                        controls::Bindings::from_config(&c)
                    }),
            ),
        };
        if let Some(f) = storage.and_then(|s| s.get_string(FILTERS_KEY)) {
            app.load_filters(&f);
        }
        app.home.rescan();
        // Las ROMs solo se abren desde la carpeta de ROMs (pantalla Inicio).
        match cli_path {
            Some(p) if home::is_rom(&p) => app.home.notice = Some(ROM_OUTSIDE.into()),
            Some(p) => {
                app.open(p);
                app.view = View::List;
            }
            None => {
                if let Some(p) = remembered {
                    app.open(p);
                }
            }
        }
        app
    }

    fn open(&mut self, path: PathBuf) {
        match dex_core::load(&path) {
            Ok(save) => {
                self.save = Some(save);
                self.error = None;
            }
            Err(e) => self.error = Some(error_text(&e)),
        }
        self.path = Some(path);
    }

    fn pick_file(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("Partida de Game Boy", &["sav"])
            .add_filter("Todos los archivos", &["*"])
            .pick_file();
        if let Some(p) = picked {
            self.open(p);
        }
    }

    fn visible(&self, e: &DexEntry) -> bool {
        if !self.filter.matches(e) || !self.ver_ok(e.dex) {
            return false;
        }
        let q = self.search.trim().trim_start_matches('#').to_lowercase();
        if q.is_empty() {
            return true;
        }
        match q.parse::<u16>() {
            Ok(n) => e.dex == n,
            Err(_) => e.name.to_lowercase().contains(&q),
        }
    }

    // ------------------------------------------------------------ barras

    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            pixel_text(ui, "LIVING DEX", 15.0);
            ui.label(RichText::new(self.save.as_ref().map_or("", |s| s.game)).color(MUTE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (view, label) in [
                    (View::Map, &format!("{} Mapa", icon::MAP)),
                    (View::Boxes, &format!("{} Cajas", icon::BOXES)),
                    (View::List, &format!("{} Lista", icon::LIST)),
                    (View::Play, &format!("{} Jugar", icon::GAMEPAD)),
                    (View::Home, &format!("{} Inicio", icon::HOUSE)),
                ] {
                    if tab(ui, label, self.view == view).clicked() {
                        if view == View::Home {
                            self.go_home();
                        } else {
                            self.view = view;
                        }
                    }
                }
            });
        });
    }

    fn dock(&self, ui: &mut egui::Ui) {
        let (held, registered, total, pending) = self.save.as_ref().map_or((0, 0, 151, 0), |s| {
            let m = s.summary();
            (m.held, m.registered, m.total, m.pending)
        });
        ui.horizontal(|ui| {
            ui.set_height(36.0);
            pixel_text_plain(ui, "POKéDEX", 11.0, INK);
            let right = format!("{held}/{total}");
            let right_w = 80.0;
            let w = (ui.available_width() - right_w - 14.0).max(40.0);
            let (rect, resp) = ui.allocate_exact_size(vec2(w, 12.0), Sense::hover());
            progress_bar(ui.painter(), rect, held, registered, total);
            resp.on_hover_text(format!(
                "Lo tienes: {held} · Registrados sin tener: {registered} · Te faltan: {} ·                  Falta evolucionar: {pending}",
                total - held
            ));
            pixel_text_plain(ui, &right, 11.0, INK);
        });
    }

    // ------------------------------------------------------------ contenido

    fn content(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("{} Abrir .sav…", icon::FOLDER)).clicked() {
                self.pick_file();
            }
            let reload = ui.add_enabled(
                self.path.is_some(),
                egui::Button::new(format!("{} Recargar", icon::RELOAD)),
            );
            if reload
                .on_hover_text("Vuelve a leer el archivo después de guardar en el juego")
                .clicked()
            {
                if let Some(p) = self.path.clone() {
                    self.open(p);
                }
            }
            if self.play.live.is_some() {
                ui.label(RichText::new("● En vivo desde Jugar").color(OK))
                    .on_hover_text(
                        "Los datos vienen del juego que tienes abierto en la pestaña Jugar",
                    );
            } else if let Some(p) = &self.path {
                ui.label(RichText::new(file_name(p)).color(MUTE))
                    .on_hover_text(p.display().to_string());
            }
        });

        if let Some(err) = &self.error {
            aviso(ui, err);
        }

        let Some(save) = self.save.take() else {
            if self.error.is_none() {
                self.home(ui);
            }
            return;
        };

        self.trainer_window(ui, &save);

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for f in Filter::ALL {
                if f != Filter::Shiny || save.generation >= 2 {
                    ui.selectable_value(&mut self.filter, f, f.label());
                }
            }
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(format!("{} Buscar…", icon::SEARCH))
                    .desired_width(200.0),
            );
        });
        ui.horizontal_wrapped(|ui| {
            self.version_picker(ui, save.generation);
            self.ver_filter_picker(ui, save.generation);
            if save.generation >= 2 {
                egui::ComboBox::from_id_salt("region")
                    .selected_text(self.region.map_or("Región: todas".into(), |r| format!("Solo {r}")))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.region, None, "Todas");
                        for r in mapa::regions(save.generation) {
                            ui.selectable_value(&mut self.region, Some(r.name), format!("Solo {}", r.name));
                        }
                    })
                    .response
                    .on_hover_text("Solo los que se encuentran en esa región, en el juego elegido");
            }
            ui.checkbox(&mut self.show_evo, "Evoluciones").on_hover_text(
                "Mostrar los que no se capturan en ningún sitio: se consiguen evolucionando o criando",
            );
            ui.add_space(8.0);
            ui.selectable_value(&mut self.all_places, false, "Más probable")
                .on_hover_text("En cada Pokémon, solo el mejor sitio para conseguirlo");
            ui.selectable_value(&mut self.all_places, true, "Todos los encuentros")
                .on_hover_text("Todos los sitios, del más probable al menos");
        });
        self.ensure_places(save.generation);

        let failed = self.sprites.failed();
        if failed > 0 {
            ui.label(
                RichText::new(format!(
                    "No se pudieron cargar {failed} sprites (¿sin internet?). Se reintentan al abrir la app."
                ))
                .color(MUTE)
                .small(),
            );
        }

        let clicked = match self.view {
            View::List => self.list_view(ui, &save),
            View::Boxes => self.boxes_view(ui, &save),
            View::Map => self.mapa_view(ui, &save),
            View::Play | View::Home => None,
        };
        match (clicked, self.view) {
            (Some(d), View::List | View::Map) => self.ficha = Some(d),
            (Some(d), _) => self.selected = Some(d),
            _ => {}
        }
        self.save = Some(save);
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            pixel_text_plain(ui, "Pokémon", 18.0, INK);
            ui.add_space(8.0);
            pixel_text(ui, "LIVING DEX", 44.0);
            ui.add_space(8.0);
            pixel_text_plain(ui, "tracker", 18.0, INK);
        });
        ui.add_space(28.0);
        window(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("Abre o arrastra aquí un archivo .sav de Pokémon Red, Blue o Yellow.")
                        .size(16.0),
                );
                ui.label(
                    RichText::new(
                        "Funciona con partidas de mGBA, BGB, VBA-M, SameBoy y volcados de cartucho.",
                    )
                    .color(MUTE),
                );
                ui.add_space(10.0);
                if ui.button(RichText::new(format!("{} Abrir .sav…", icon::FOLDER)).size(16.0)).clicked() {
                    self.pick_file();
                }
            });
        });
    }

    fn trainer_window(&self, ui: &mut egui::Ui, save: &TrackedSave) {
        let s = save.summary();
        window(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                pixel_text_plain(ui, &save.trainer, 15.0, INK);
                ui.label(
                    RichText::new(format!(
                        "ID {:05} · {} · {} h {:02} min · {} medallas",
                        save.trainer_id,
                        save.game,
                        save.play_time.hours,
                        save.play_time.minutes,
                        save.badges
                    ))
                    .color(MUTE),
                );
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                chip(
                    ui,
                    OK,
                    &format!("{} {}", status_label(Status::Held), s.held),
                );
                chip(ui, WARN, &format!("Registrados sin tener {}", s.registered));
                chip(ui, LINE, &format!("Te faltan {}", s.missing));
                ui.label(
                    RichText::new(format!(
                        "Pokédex: {} capturados · {} vistos",
                        s.owned, s.seen
                    ))
                    .color(MUTE),
                );
            });
        });
        if s.held_unregistered > 0 {
            aviso(
                ui,
                &format!(
                    "{} especies que tienes no están registradas en la Pokédex (marcadas con ⚠).",
                    s.held_unregistered
                ),
            );
        }
        for w in &save.warnings {
            aviso(ui, &warning_text(w));
        }
    }

    /// Devuelve la especie pulsada.
    fn list_view(&self, ui: &mut egui::Ui, save: &TrackedSave) -> Option<u16> {
        let mut clicked = None;
        for (b, chunk) in save.entries.chunks(BOX_SIZE).enumerate() {
            let shown: Vec<&DexEntry> = chunk.iter().filter(|e| self.visible(e)).collect();
            if shown.is_empty() {
                continue;
            }
            box_heading(ui, b + 1, chunk);
            let w = ui.available_width();
            let cols = (((w + GAP) / (CARD_W + GAP)).floor() as usize).max(1);
            let cw = (w - GAP * (cols - 1) as f32) / cols as f32;
            for row in shown.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for e in row {
                        if self.card(ui, e, cw) {
                            clicked = Some(e.dex);
                        }
                    }
                });
                ui.add_space(GAP - ui.spacing().item_spacing.y);
            }
        }
        clicked
    }

    /// Devuelve la casilla pulsada.
    fn boxes_view(&self, ui: &mut egui::Ui, save: &TrackedSave) -> Option<u16> {
        let mut clicked = None;
        for (b, chunk) in save.entries.chunks(BOX_SIZE).enumerate() {
            if !chunk.iter().any(|e| self.visible(e)) {
                continue;
            }
            box_heading(ui, b + 1, chunk);
            let full = ui.available_width();
            let pc_w = full.min(600.0);
            ui.horizontal(|ui| {
                ui.add_space((full - pc_w) / 2.0);
                ui.vertical(|ui| {
                    ui.set_width(pc_w);
                    double_frame(ui, |ui| {
                        let gap = 8.0;
                        let s = (ui.available_width() - gap * 4.0) / 5.0;
                        for row in 0..BOX_SIZE / 5 {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for col in 0..5 {
                                    match chunk.get(row * 5 + col) {
                                        Some(e) => {
                                            if self.slot(ui, e, s) {
                                                clicked = Some(e.dex);
                                            }
                                        }
                                        None => {
                                            ui.allocate_exact_size(vec2(s, s), Sense::hover());
                                        }
                                    }
                                }
                            });
                            ui.add_space(gap - ui.spacing().item_spacing.y);
                        }
                    });
                });
            });
            ui.add_space(8.0);
        }
        clicked
    }

    // ------------------------------------------------------------ tarjetas

    /// Tarjeta de Lista; devuelve si se pulsó.
    fn card(&self, ui: &mut egui::Ui, e: &DexEntry, w: f32) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(w, CARD_H), Sense::click());
        let hovered = resp.hovered();
        let p = ui.painter();
        let held = e.status() == Status::Held;
        let rect_draw = if hovered {
            rect.translate(vec2(0.0, -2.0))
        } else {
            rect
        };
        p.rect(
            rect_draw,
            CornerRadius::same(14),
            CARD,
            Stroke::new(1.5, if hovered { INK } else { border(e) }),
            egui::StrokeKind::Inside,
        );
        pokeball(p, rect_draw.left_top() + vec2(20.0, 20.0), 11.0, held);
        let mut num = format!("#{:03}", e.dex);
        if !e.held.is_empty() && !e.owned {
            num = format!("⚠ {num}");
        }
        p.text(
            rect_draw.right_top() + vec2(-12.0, 12.0),
            Align2::RIGHT_TOP,
            num,
            FontId::proportional(12.0),
            MUTE,
        );
        let spr = Rect::from_center_size(
            pos2(rect_draw.center().x, rect_draw.top() + 66.0),
            vec2(96.0, 96.0),
        );
        self.paint_sprite(ui, e, spr, 1.0);
        p.text(
            pos2(rect_draw.center().x, rect_draw.top() + 124.0),
            Align2::CENTER_TOP,
            e.name,
            FontId::proportional(16.0),
            INK,
        );
        p.text(
            pos2(rect_draw.center().x, rect_draw.top() + 148.0),
            Align2::CENTER_TOP,
            sub_line(e),
            FontId::proportional(12.0),
            if held {
                MUTE
            } else {
                border(e).gamma_multiply(1.2)
            },
        );
        let places = self.places_of(e.dex);
        let where_ = match places {
            [] => "Sin ubicación en este juego".to_owned(),
            [p] => ficha::short_place(p),
            [p, ..] if !self.all_places => ficha::short_place(p),
            [p, rest @ ..] => format!("{} +{}", ficha::short_place(p), rest.len()),
        };
        let mut job = egui::text::LayoutJob::single_section(
            where_,
            egui::TextFormat::simple(FontId::proportional(11.0), MUTE),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect_draw.width() - 16.0);
        let galley = p.layout_job(job);
        p.galley(
            pos2(
                rect_draw.center().x - galley.size().x / 2.0,
                rect_draw.top() + 168.0,
            ),
            galley,
            MUTE,
        );
        let clicked = resp.clicked();
        let v = self.places.as_ref().map(|p| p.0);
        resp.on_hover_ui(|ui| details(ui, e, v));
        clicked
    }

    /// Casilla de Cajas; devuelve si se pulsó.
    fn slot(&self, ui: &mut egui::Ui, e: &DexEntry, s: f32) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), Sense::click());
        let dim = if self.visible(e) { 1.0 } else { 0.25 };
        let p = ui.painter();
        let stroke = if resp.hovered() || self.selected == Some(e.dex) {
            ACCENT
        } else {
            border(e)
        };
        p.rect(
            rect,
            CornerRadius::same(10),
            HOVER.gamma_multiply(dim),
            Stroke::new(1.5, stroke.gamma_multiply(dim)),
            egui::StrokeKind::Inside,
        );
        let spr = Rect::from_center_size(rect.center(), rect.size() * 0.8);
        self.paint_sprite(ui, e, spr, dim);
        if dim == 1.0 {
            pokeball(
                p,
                rect.left_top() + vec2(12.0, 12.0),
                8.0,
                e.status() == Status::Held,
            );
        }
        p.text(
            rect.right_bottom() + vec2(-6.0, -3.0),
            Align2::RIGHT_BOTTOM,
            format!("#{:03}", e.dex),
            FontId::proportional(11.0),
            MUTE.gamma_multiply(dim),
        );
        let clicked = resp.clicked();
        let v = self.places.as_ref().map(|p| p.0);
        resp.on_hover_ui(|ui| details(ui, e, v));
        clicked
    }

    fn paint_sprite(&self, ui: &egui::Ui, e: &DexEntry, rect: Rect, alpha: f32) {
        // Si tienes uno variocolor, se muestra variocolor (la normal mientras carga).
        let shiny = e.held.iter().any(|h| h.shiny);
        let shiny_art = shiny
            .then(|| self.sprites.art(e.dex, sprites::Art::Shiny))
            .flatten();
        let Some(sprite) = shiny_art.or_else(|| self.sprites.get(e.dex)) else {
            return;
        };
        let img = if e.status() == Status::Held {
            egui::Image::new(&sprite.color).tint(Color32::WHITE.gamma_multiply(alpha))
        } else {
            // Silueta como en LivingDex: blanca al 22 % de opacidad.
            egui::Image::new(&sprite.silhouette).tint(Color32::WHITE.gamma_multiply(0.22 * alpha))
        };
        img.paint_at(ui, rect);
        if shiny {
            ui.painter().text(
                rect.right_top() + vec2(-2.0, 2.0),
                Align2::RIGHT_TOP,
                icon::STAR,
                FontId::proportional((rect.height() * 0.18).max(11.0)),
                ACCENT,
            );
        }
    }
}

impl eframe::App for TrackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sprites.poll(&ctx);
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()))
        {
            if home::is_rom(&p) {
                self.go_home();
                self.home.notice = Some(ROM_OUTSIDE.into());
            } else {
                self.open(p);
            }
        }

        let playing = self.view == View::Play;
        let on_home = self.view == View::Home;
        if playing || on_home {
            // Que Enter / flechas vayan al juego y no activen botones con foco.
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        // El mando se lee siempre, para no acumular eventos.
        ctx.input(|i| self.controls.poll(i));
        // En Inicio el juego queda en pausa; sigue solo al volver.
        if !on_home {
            self.tick_play(&ctx, playing && focused);
        }
        self.controls_window(&ctx);
        self.clock_window(&ctx);
        self.ficha_window(&ctx);

        let bar = egui::Frame::new()
            .fill(NAV)
            .inner_margin(egui::Margin::symmetric(16, 4));
        egui::Panel::top("nav")
            .frame(bar)
            .show(ui, |ui| self.nav(ui));
        egui::Panel::bottom("dock")
            .frame(bar)
            .show(ui, |ui| self.dock(ui));
        if self.view == View::Boxes {
            if let Some(save) = self.save.take() {
                egui::Panel::right("casilla")
                    .exact_size(300.0)
                    .resizable(false)
                    .frame(egui::Frame::new().fill(CARD).inner_margin(12))
                    .show(ui, |ui| self.side_card(ui, &save));
                self.save = Some(save);
            }
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(if self.view == View::Play { 12 } else { 0 }),
            )
            .show(ui, |ui| {
                if on_home {
                    self.home_view(ui, focused && !self.play.show_controls);
                    return;
                }
                if self.view == View::Play {
                    self.play_view(ui);
                    return;
                }
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let full = ui.available_width();
                        let w = (full - 32.0).min(MAX_W);
                        ui.horizontal(|ui| {
                            ui.add_space((full - w) / 2.0);
                            ui.vertical(|ui| {
                                ui.set_width(w);
                                self.content(ui);
                                ui.add_space(24.0);
                            });
                        });
                    });
            });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(p) = &self.path {
            storage.set_string(LAST_PATH_KEY, p.display().to_string());
        }
        if let Some(d) = &self.home.dir {
            storage.set_string(ROM_DIR_KEY, d.display().to_string());
        }
        storage.set_string(CONTROLS_KEY, self.controls.bindings.to_config());
        storage.set_string(FILTERS_KEY, self.filters_config());
        if let Some(emu) = &mut self.play.emu {
            emu.flush_save();
        }
    }
}

const ROM_OUTSIDE: &str = "Las ROMs se juegan desde tu carpeta de ROMs: pon el archivo en esa \
     carpeta (o elige la carpeta donde está) y aparecerá aquí.";

// ---------------------------------------------------------------- piezas

/// Phosphor icons (regular, MIT), codepoints from the egui-phosphor crate.
mod icon {
    pub const GAMEPAD: &str = "\u{E26E}";
    pub const HOUSE: &str = "\u{E2C2}";
    pub const SAVE: &str = "\u{E248}";
    pub const CARET_DOWN: &str = "\u{E136}";
    pub const CARET_UP: &str = "\u{E13C}";
    pub const TRASH: &str = "\u{E4A6}";
    pub const PLUS: &str = "\u{E3D4}";
    pub const IMPORT: &str = "\u{E232}";
    pub const BACK: &str = "\u{E058}";
    pub const FILE: &str = "\u{E230}";
    pub const LIST: &str = "\u{E2F2}";
    pub const BOXES: &str = "\u{E464}";
    pub const MAP: &str = "\u{E31A}";
    pub const FOLDER: &str = "\u{E256}";
    pub const RELOAD: &str = "\u{E036}";
    pub const RESET: &str = "\u{E038}";
    pub const SEARCH: &str = "\u{E30C}";
    pub const FAST_FORWARD: &str = "\u{E6A6}";
    pub const PLAY: &str = "\u{E3D0}";
    pub const PAUSE: &str = "\u{E39E}";
    pub const GEAR: &str = "\u{E270}";
    pub const CLOCK: &str = "\u{E19A}";
    pub const STAR: &str = "\u{E46A}";
    pub const TREE: &str = "\u{E6DA}";
    pub const SOUND: &str = "\u{E44A}";
    pub const MUTED: &str = "\u{E45C}";
}

fn setup_style(ctx: &egui::Context) {
    // Icon font as a fallback, so icons mix into ordinary labels.
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "phosphor".into(),
        egui::FontData::from_static(include_bytes!("../assets/Phosphor.ttf")).into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push("phosphor".into());
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = CARD;
        v.widgets.noninteractive.fg_stroke.color = INK;
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            w.corner_radius = CornerRadius::same(10);
            w.fg_stroke.color = INK;
        }
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.inactive.bg_fill = CARD;
        v.widgets.inactive.bg_stroke = Stroke::new(1.5, LINE);
        v.widgets.hovered.weak_bg_fill = HOVER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.5, INK);
        v.widgets.active.weak_bg_fill = HOVER;
        v.widgets.active.bg_stroke = Stroke::new(1.5, INK);
        v.selection.bg_fill = HOVER;
        v.selection.stroke = Stroke::new(1.5, INK);
        v.window_stroke = Stroke::new(1.5, LINE);
        s.spacing.button_padding = vec2(14.0, 6.0);
        s.spacing.item_spacing = vec2(8.0, 8.0);
    });
}

fn file_name(p: &std::path::Path) -> String {
    p.file_name().map_or_else(
        || p.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn border(e: &DexEntry) -> Color32 {
    if e.pending_from.is_some() {
        return SHADOW;
    }
    match e.status() {
        Status::Held => OK,
        Status::Registered => WARN,
        Status::Missing => LINE,
    }
}

fn sub_line(e: &DexEntry) -> String {
    match e.status() {
        Status::Held => {
            let h = &e.held[0];
            let more = if e.held.len() > 1 {
                format!(" (+{})", e.held.len() - 1)
            } else {
                String::new()
            };
            format!("{} · Nv {}{more}", location_label(h.location), h.level)
        }
        _ if e.pending_from.is_some() => pending_text(e),
        Status::Registered => "Registrado, no lo tienes".into(),
        Status::Missing if e.seen => "Visto".into(),
        Status::Missing => "Te falta".into(),
    }
}

/// "Evolución pendiente: evoluciona un Bulbasaur repetido".
fn pending_text(e: &DexEntry) -> String {
    let from = e
        .pending_from
        .and_then(dex_core::species::name)
        .unwrap_or("?");
    format!("Evolución pendiente: evoluciona un {from} repetido")
}

fn item_name(i: Item) -> &'static str {
    match i {
        Item::MoonStone => "Piedra Lunar",
        Item::FireStone => "Piedra Fuego",
        Item::ThunderStone => "Piedra Trueno",
        Item::WaterStone => "Piedra Agua",
        Item::LeafStone => "Piedra Hoja",
        Item::SunStone => "Piedra Solar",
        Item::KingsRock => "Roca del Rey",
        Item::MetalCoat => "Revestimiento Metálico",
        Item::DragonScale => "Escama Dragón",
        Item::UpGrade => "Mejora",
    }
}

/// "Mt. Moon (oculto), Ruta 2 (suelo)".
fn item_places(i: Item, v: Version) -> String {
    let list: Vec<String> = dex_core::items::places(i, v)
        .into_iter()
        .map(|(m, how)| {
            let how = match how {
                How::Ground => "suelo",
                How::Hidden => "oculto",
                How::Shop => "tienda",
                How::Gift => "regalo",
            };
            format!("{m} ({how})")
        })
        .collect();
    if list.is_empty() {
        format!("no se consigue en {}", play::version_label(v))
    } else {
        list.join(", ")
    }
}

/// Qué pide cada paso de la evolución pendiente: objeto (y dónde está en el
/// juego `v`), intercambio o amistad. Los pasos por nivel no se listan.
fn pending_needs(e: &DexEntry, v: Version) -> Vec<String> {
    let Some(from) = e.pending_from else {
        return Vec::new();
    };
    dex_core::items::steps(from, e.dex)
        .into_iter()
        .filter_map(|(d, evo)| {
            let to = dex_core::species::name(d)?;
            Some(match evo {
                Evo::Item(i) => format!("{to}: {} — {}", item_name(i), item_places(i, v)),
                Evo::Trade(Some(i)) => format!(
                    "{to}: intercambio con {} equipado — {}",
                    item_name(i),
                    item_places(i, v)
                ),
                Evo::Trade(None) => format!("{to}: por intercambio"),
                Evo::Happiness => format!("{to}: por amistad"),
                Evo::Level | Evo::Base => return None,
            })
        })
        .collect()
}

/// Texto de evolución pendiente y lo que necesita (si se sabe el juego).
fn pending_ui(ui: &mut egui::Ui, e: &DexEntry, v: Option<Version>) {
    if e.pending_from.is_none() {
        return;
    }
    ui.colored_label(SHADOW, pending_text(e));
    for line in v.map(|v| pending_needs(e, v)).unwrap_or_default() {
        ui.label(RichText::new(format!("• {line}")).color(INK).small());
    }
}

fn details(ui: &mut egui::Ui, e: &DexEntry, v: Option<Version>) {
    ui.label(RichText::new(format!("#{:03} {}", e.dex, e.name)).strong());
    ui.label(status_label(e.status()));
    pending_ui(ui, e, v);
    if !e.held.is_empty() && !e.owned {
        ui.colored_label(WARN, "⚠ Lo tienes, pero no está registrado en la Pokédex");
    }
    let dex = if e.owned {
        "capturado"
    } else if e.seen {
        "visto"
    } else {
        "sin ver"
    };
    ui.label(RichText::new(format!("Pokédex: {dex}")).color(MUTE));
    for h in &e.held {
        ui.label(format!(
            "• {} — {} · Nv {}",
            location_label(h.location),
            h.nickname,
            h.level
        ));
    }
}

/// Texto "pixelado" amarillo con sombra azul, como los títulos de LivingDex.
fn pixel_text(ui: &mut egui::Ui, text: &str, size: f32) {
    let font = FontId::monospace(size);
    let shadow = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), SHADOW);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, ACCENT);
    let off = (size / 7.0).clamp(2.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(galley.size() + vec2(off, off), Sense::hover());
    ui.painter()
        .galley(rect.min + vec2(off, off), shadow, SHADOW);
    ui.painter().galley(rect.min, galley, ACCENT);
}

fn pixel_text_plain(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) {
    ui.label(
        RichText::new(text)
            .font(FontId::monospace(size))
            .color(color),
    );
}

/// Pestaña de la barra superior (como `.top button` en LivingDex). Tamaño fijo
/// y dibujada a mano: con `Button` dentro de un layout derecha-a-izquierda las
/// áreas de clic se solapaban y "Lista" se llevaba los clics de "Cajas".
fn tab(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let font = FontId::proportional(15.0);
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), INK)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(vec2(text_w + 28.0, 44.0), Sense::click());
    let p = ui.painter();
    let (bg, color) = if selected {
        (BG, Color32::WHITE)
    } else if resp.hovered() {
        (Color32::from_gray(0x1a), Color32::WHITE)
    } else {
        (Color32::TRANSPARENT, Color32::from_gray(0xcc))
    };
    p.rect_filled(rect, 0.0, bg);
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, color);
    if selected {
        p.hline(
            rect.x_range(),
            rect.bottom() - 1.5,
            Stroke::new(3.0, Color32::WHITE),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn box_heading(ui: &mut egui::Ui, n: usize, chunk: &[DexEntry]) {
    let held = chunk.iter().filter(|e| e.status() == Status::Held).count();
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        pixel_text(ui, &format!("CAJA {n}"), 14.0);
        ui.label(
            RichText::new(format!(
                "#{:03}–#{:03} · {held}/{}",
                chunk[0].dex,
                chunk[chunk.len() - 1].dex,
                chunk.len()
            ))
            .color(MUTE),
        );
    });
    let y = ui.cursor().top() + 2.0;
    ui.painter()
        .hline(ui.max_rect().x_range(), y, Stroke::new(2.0, LINE));
    ui.add_space(12.0);
}

/// Ventana con borde doble, como `.window` / `.pc` en LivingDex.
fn double_frame<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .stroke(Stroke::new(2.0, INK))
        .corner_radius(12)
        .inner_margin(3)
        .show(ui, |ui| {
            egui::Frame::new()
                .stroke(Stroke::new(2.0, INK))
                .corner_radius(9)
                .fill(CARD)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    add(ui)
                })
                .inner
        })
        .inner
}

fn window(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(10.0);
    double_frame(ui, add);
    ui.add_space(4.0);
}

/// Aviso con borde ámbar, como `.aviso` en LivingDex.
fn aviso(ui: &mut egui::Ui, text: &str) {
    let resp = egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.5, WARN))
        .corner_radius(10)
        .inner_margin(egui::Margin {
            left: 16,
            right: 14,
            top: 8,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(WARN, "⚠");
                ui.label(text);
            });
        })
        .response;
    let r = resp.rect;
    ui.painter().rect_filled(
        Rect::from_min_size(r.min, vec2(6.0, r.height())),
        CornerRadius {
            nw: 10,
            sw: 10,
            ne: 0,
            se: 0,
        },
        WARN,
    );
}

fn chip(ui: &mut egui::Ui, color: Color32, text: &str) {
    egui::Frame::new()
        .stroke(Stroke::new(1.5, color))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(INK));
        });
}

/// Poké Ball: roja si lo tienes, gris si no (el checkbox de LivingDex).
fn pokeball(p: &egui::Painter, c: egui::Pos2, r: f32, caught: bool) {
    let (top, bot) = if caught {
        (RED, Color32::WHITE)
    } else {
        (BALL_TOP, BALL_BOT)
    };
    p.circle_filled(c, r, bot);
    let pts: Vec<egui::Pos2> = (0..=24)
        .map(|i| {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 24.0);
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(egui::Shape::convex_polygon(pts, top, Stroke::NONE));
    p.hline(
        (c.x - r)..=(c.x + r),
        c.y,
        Stroke::new(r * 0.22, Color32::from_gray(0x11)),
    );
    p.circle_stroke(c, r, Stroke::new(1.5, Color32::from_gray(0x11)));
    p.circle(
        c,
        r * 0.32,
        Color32::WHITE,
        Stroke::new(r * 0.16, Color32::from_gray(0x11)),
    );
}

/// Barra del dock: degradado rojo→amarillo (los que tienes) + franjas ámbar
/// (registrados sin tener), como `#fill` / `#pfill` en LivingDex.
fn progress_bar(p: &egui::Painter, rect: Rect, held: usize, registered: usize, total: usize) {
    p.rect_filled(rect, 6, Color32::from_gray(0x33));
    let clip = p.with_clip_rect(rect);
    let total = total.max(1) as f32;
    let held_w = rect.width() * held as f32 / total;
    let reg_w = rect.width() * registered as f32 / total;

    if held_w > 0.0 {
        let r = Rect::from_min_size(rect.min, vec2(held_w, rect.height()));
        let end = lerp_color(RED, ACCENT, 1.0);
        let mut m = egui::Mesh::default();
        m.colored_vertex(r.left_top(), RED);
        m.colored_vertex(r.right_top(), end);
        m.colored_vertex(r.right_bottom(), end);
        m.colored_vertex(r.left_bottom(), RED);
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        clip.add(m);
    }
    if reg_w > 0.0 {
        let r = Rect::from_min_size(
            pos2(rect.left() + held_w, rect.top()),
            vec2(reg_w, rect.height()),
        );
        let stripes = clip.with_clip_rect(r.intersect(rect));
        stripes.rect_filled(r, 0, WARN);
        let h = r.height();
        let mut x = r.left() - h;
        while x < r.right() {
            stripes.line_segment(
                [pos2(x, r.bottom()), pos2(x + h, r.top())],
                Stroke::new(2.8, Color32::from_rgb(0x8a, 0x64, 0x00)),
            );
            x += 8.0;
        }
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
