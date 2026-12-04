//! Dónde encontrar cada Pokémon (línea "Dónde" de Lista, tarjeta de Cajas) y la
//! ficha de un Pokémon: ubicaciones por juego, su imagen en cada juego,
//! variocolor y, para Unown, sus 26 formas.

use dex_core::live::{self, Place, Version};
use dex_core::TrackedSave;
use eframe::egui::{self, vec2, Color32, RichText, Sense};

use crate::play::{method_label, version_label};
use crate::sprites::Art;
use crate::{
    border, location_label, pending_ui, pixel_text_plain, status_label, Filter, TrackerApp,
    VerFilter, ACCENT, INK, LINE, MUTE, OK,
};

const GEN1: [Version; 3] = [Version::Red, Version::Blue, Version::Yellow];
const GEN2: [Version; 3] = [Version::Gold, Version::Silver, Version::Crystal];

fn versions(generation: u8) -> [Version; 3] {
    if generation == 1 {
        GEN1
    } else {
        GEN2
    }
}

fn times_label(times: u8) -> String {
    if times & 7 == 7 {
        return String::new();
    }
    let names: Vec<&str> = [(1, "mañana"), (2, "día"), (4, "noche")]
        .into_iter()
        .filter(|(b, _)| times & b != 0)
        .map(|(_, n)| n)
        .collect();
    format!(" · {}", names.join("/"))
}

/// "Ruta 29 · Hierba alta".
pub(crate) fn short_place(p: &Place) -> String {
    format!("{} · {}", p.map, method_label(p.method))
}

/// "Hierba alta · Nv 2–4 · 30 % · noche" (sin nivel ni % si es de guion).
fn place_detail(p: &Place) -> String {
    let mut s = method_label(p.method).to_owned();
    if p.max_level > 0 {
        if p.min_level == p.max_level {
            s += &format!(" · Nv {}", p.min_level);
        } else {
            s += &format!(" · Nv {}–{}", p.min_level, p.max_level);
        }
    }
    if p.chance > 0 {
        s += &format!(" · {} %", p.chance);
    }
    s + &times_label(p.times)
}

fn place_rows(ui: &mut egui::Ui, places: &[Place]) {
    if places.is_empty() {
        ui.label(
            RichText::new("No aparece en este juego: evolución, crianza o intercambio.")
                .color(MUTE)
                .small(),
        );
    }
    for p in places {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(p.map).color(INK));
            ui.label(RichText::new(place_detail(p)).color(MUTE).small());
        });
    }
}

impl TrackerApp {
    /// Juego cuyas ubicaciones se muestran: el que se está jugando, si no el
    /// elegido en el selector, si no el primero de la generación.
    pub(crate) fn dex_version(&self, generation: u8) -> Version {
        let live = self
            .play
            .live
            .as_ref()
            .and_then(|_| self.play.emu.as_ref()?.version);
        let vs = versions(generation);
        live.or(self.dex_version)
            .filter(|v| vs.contains(v))
            .unwrap_or(vs[0])
    }

    /// Calcula (una vez por juego) dónde está cada especie.
    pub(crate) fn ensure_places(&mut self, generation: u8) {
        let v = self.dex_version(generation);
        if self.places.as_ref().is_none_or(|(pv, _)| *pv != v) {
            let all = (1..=251).map(|d| live::places(d, v)).collect();
            self.places = Some((v, all));
        }
        if self.avail.as_ref().is_none_or(|(g, _)| *g != generation) {
            let vs = versions(generation);
            let all = (1..=251)
                .map(|d| vs.map(|v| !live::places(d, v).is_empty()))
                .collect();
            self.avail = Some((generation, all));
        }
    }

    /// Filtros "Versión" y "Evoluciones" (como en LivingDex web).
    pub(crate) fn ver_ok(&self, dex: u16) -> bool {
        let Some((generation, avail)) = &self.avail else {
            return true;
        };
        let Some(a) = avail.get(usize::from(dex) - 1) else {
            return true;
        };
        if !self.show_evo && !a.contains(&true) {
            return false;
        }
        if let Some(r) = self.region.filter(|_| *generation >= 2) {
            let found = self.places_of(dex).iter().any(|p| {
                crate::mapa::zone_of(p.map, *generation)
                    .is_some_and(|(i, _)| crate::mapa::regions(*generation)[i].name == r)
            });
            if !found {
                return false;
            }
        }
        match self.ver_filter {
            VerFilter::All => true,
            VerFilter::Only(v) => match versions(*generation).iter().position(|o| *o == v) {
                Some(i) => a[i] && a.contains(&false),
                None => true,
            },
            VerFilter::Special => self
                .places_of(dex)
                .first()
                .is_none_or(|p| p.method == dex_core::gen1::encounters::Method::Trade),
        }
    }

    pub(crate) fn ver_filter_picker(&mut self, ui: &mut egui::Ui, generation: u8) {
        let label = |f: VerFilter| match f {
            VerFilter::All => "Versión: todas".to_owned(),
            VerFilter::Only(v) => format!("Solo {}", version_label(v)),
            VerFilter::Special => "Especiales".to_owned(),
        };
        let mut f = self.ver_filter;
        if matches!(f, VerFilter::Only(v) if !versions(generation).contains(&v)) {
            f = VerFilter::All;
        }
        egui::ComboBox::from_id_salt("ver_filter")
            .selected_text(label(f))
            .show_ui(ui, |ui| {
                let opts = std::iter::once(VerFilter::All)
                    .chain(versions(generation).map(VerFilter::Only))
                    .chain([VerFilter::Special]);
                for o in opts {
                    ui.selectable_value(&mut f, o, label(o));
                }
            })
            .response
            .on_hover_text(
                "Solo X: se encuentra en ese juego y falta en otro de su generación.                  Especiales: no se captura en este juego, o solo por intercambio.",
            );
        self.ver_filter = f;
    }

    /// `show=..;ver=..;evo=..;todos=..` (se guarda al cerrar).
    pub(crate) fn filters_config(&self) -> String {
        let show = Filter::ALL
            .iter()
            .position(|f| *f == self.filter)
            .unwrap_or(0);
        let ver = match self.ver_filter {
            VerFilter::All => "all".to_owned(),
            VerFilter::Special => "special".to_owned(),
            VerFilter::Only(v) => version_label(v).to_owned(),
        };
        format!(
            "show={show};ver={ver};evo={};todos={};region={}",
            u8::from(self.show_evo),
            u8::from(self.all_places),
            self.region.unwrap_or("todas")
        )
    }

    pub(crate) fn load_filters(&mut self, cfg: &str) {
        for (k, v) in cfg.split(';').filter_map(|kv| kv.split_once('=')) {
            match k {
                "show" => {
                    if let Some(f) = v.parse().ok().and_then(|i: usize| Filter::ALL.get(i)) {
                        self.filter = *f;
                    }
                }
                "ver" => {
                    self.ver_filter = match v {
                        "special" => VerFilter::Special,
                        _ => GEN1
                            .into_iter()
                            .chain(GEN2)
                            .find(|o| version_label(*o) == v)
                            .map_or(VerFilter::All, VerFilter::Only),
                    }
                }
                "evo" => self.show_evo = v != "0",
                "todos" => self.all_places = v == "1",
                "region" => {
                    self.region = crate::mapa::regions(2)
                        .iter()
                        .map(|r| r.name)
                        .find(|n| *n == v)
                }
                _ => {}
            }
        }
    }

    /// Los sitios a mostrar según el modo: el mejor, o todos.
    fn shown<'a>(&self, places: &'a [Place]) -> &'a [Place] {
        if self.all_places {
            places
        } else {
            &places[..places.len().min(1)]
        }
    }

    pub(crate) fn places_of(&self, dex: u16) -> &[Place] {
        self.places
            .as_ref()
            .and_then(|(_, all)| all.get(usize::from(dex) - 1))
            .map_or(&[], Vec::as_slice)
    }

    /// Selector "Juego" de la barra de filtros (no mientras se juega).
    pub(crate) fn version_picker(&mut self, ui: &mut egui::Ui, generation: u8) {
        let current = self.dex_version(generation);
        if self.play.live.is_some() {
            ui.label(RichText::new(format!("Dónde: {}", version_label(current))).color(MUTE));
            return;
        }
        let mut v = current;
        egui::ComboBox::from_id_salt("dex_version")
            .selected_text(format!("Dónde: {}", version_label(v)))
            .show_ui(ui, |ui| {
                for o in versions(generation) {
                    ui.selectable_value(&mut v, o, version_label(o));
                }
            });
        if v != current {
            self.dex_version = Some(v);
        }
    }

    /// Tarjeta de la derecha en Cajas: la casilla elegida y dónde encontrarla.
    pub(crate) fn side_card(&mut self, ui: &mut egui::Ui, save: &TrackedSave) {
        ui.add_space(12.0);
        let Some(e) = self
            .selected
            .and_then(|d| save.entries.get(usize::from(d) - 1))
        else {
            ui.label(RichText::new("Elige una casilla para ver dónde encontrarlo.").color(MUTE));
            return;
        };
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
            self.paint_sprite(ui, e, rect, 1.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("#{:03}", e.dex)).color(MUTE));
                ui.label(RichText::new(e.name).color(INK).size(18.0));
                ui.label(RichText::new(status_label(e.status())).color(border(e)));
                pending_ui(ui, e, Some(self.dex_version(save.generation)));
            });
        });
        ui.add_space(6.0);
        let v = self.dex_version(save.generation);
        ui.label(RichText::new(format!("Dónde, en {}", version_label(v))).color(ACCENT));
        place_rows(ui, self.shown(self.places_of(e.dex)));
        ui.add_space(8.0);
        if ui.button("Ver ficha ›").clicked() {
            self.ficha = Some(e.dex);
        }
    }

    /// Ficha del Pokémon (ventana).
    pub(crate) fn ficha_window(&mut self, ctx: &egui::Context) {
        let (Some(dex), Some(save)) = (self.ficha, self.save.as_ref()) else {
            return;
        };
        let Some(e) = save.entries.get(usize::from(dex) - 1).cloned() else {
            return;
        };
        let generation = save.generation;
        let version = self.dex_version(generation);
        let by_game: Vec<(Version, Vec<Place>)> = versions(generation)
            .into_iter()
            .map(|v| (v, live::places(dex, v)))
            .collect();
        let mut close = false;
        let resp = egui::Modal::new(egui::Id::unique("ficha")).show(ctx, |ui| {
            ui.set_width(520.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(96.0, 96.0), Sense::hover());
                self.paint_sprite(ui, &e, rect, 1.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("#{:03}", e.dex)).color(MUTE));
                    pixel_text_plain(ui, e.name, 20.0, INK);
                    ui.label(RichText::new(status_label(e.status())).color(border(&e)));
                    pending_ui(ui, &e, Some(version));
                });
            });
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.6)
                .show(ui, |ui| {
                    for h in &e.held {
                        let form = h.form.map(|c| format!(" ({c})")).unwrap_or_default();
                        ui.label(format!(
                            "• {} — {}{form} · Nv {}",
                            location_label(h.location),
                            h.nickname,
                            h.level
                        ));
                    }
                    ui.add_space(6.0);
                    pixel_text_plain(ui, "UBICACIONES", 14.0, ACCENT);
                    for (v, places) in &by_game {
                        ui.add_space(4.0);
                        ui.label(RichText::new(version_label(*v)).color(INK).strong());
                        place_rows(ui, self.shown(places));
                    }
                    ui.add_space(8.0);
                    pixel_text_plain(ui, "POR JUEGO", 14.0, ACCENT);
                    let mut arts = vec![];
                    if dex <= 151 {
                        arts.extend([(Art::RedBlue, "Rojo/Azul"), (Art::Yellow, "Amarillo")]);
                    }
                    arts.extend([
                        (Art::Gold, "Oro"),
                        (Art::Silver, "Plata"),
                        (Art::Crystal, "Cristal"),
                        (Art::Shiny, "Variocolor"),
                    ]);
                    ui.horizontal_wrapped(|ui| {
                        for (art, name) in arts {
                            self.art_tile(ui, dex, art, name, true);
                        }
                    });
                    if dex == 201 {
                        let have: Vec<char> = e.held.iter().filter_map(|h| h.form).collect();
                        let n = ('A'..='Z').filter(|c| have.contains(c)).count();
                        ui.add_space(8.0);
                        pixel_text_plain(ui, "FORMAS", 14.0, ACCENT);
                        ui.label(RichText::new(format!("Tienes {n} de 26 (en color)")).color(MUTE));
                        ui.horizontal_wrapped(|ui| {
                            for (i, c) in ('A'..='Z').enumerate() {
                                let held = have.contains(&c);
                                self.art_tile(ui, dex, Art::Unown(i as u8), &c.to_string(), held);
                            }
                        });
                    }
                });
            ui.add_space(8.0);
            if ui.button("Cerrar").clicked() {
                close = true;
            }
        });
        if close || resp.should_close() {
            self.ficha = None;
        }
    }

    /// Un recuadro con la imagen `art` y su nombre debajo; `color` = a todo
    /// color (si no, silueta).
    fn art_tile(&mut self, ui: &mut egui::Ui, dex: u16, art: Art, name: &str, color: bool) {
        let small = matches!(art, Art::Unown(_));
        let s = if small { 44.0 } else { 72.0 };
        ui.vertical(|ui| {
            ui.set_width(s);
            let (rect, _) = ui.allocate_exact_size(vec2(s, s), Sense::hover());
            ui.painter().rect_stroke(
                rect,
                6,
                egui::Stroke::new(1.0, if color && small { OK } else { LINE }),
                egui::StrokeKind::Inside,
            );
            if let Some(sp) = self.sprites.art(dex, art) {
                let img = if color {
                    egui::Image::new(&sp.color)
                } else {
                    egui::Image::new(&sp.silhouette).tint(Color32::WHITE.gamma_multiply(0.22))
                };
                img.paint_at(ui, rect.shrink(2.0));
            }
            ui.label(
                RichText::new(name)
                    .color(if color { INK } else { MUTE })
                    .small(),
            );
        });
    }
}
