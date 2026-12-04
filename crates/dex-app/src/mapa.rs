//! Vista "Mapa" (maqueta aprobada): Kanto / Johto dibujados por la app (sin
//! imágenes del juego) con las zonas de LivingDex web, coloreadas por progreso,
//! y el panel de la zona elegida con sus Pokémon.

use dex_core::live::Place;
use dex_core::{DexEntry, Status, TrackedSave};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke};

use crate::ficha::short_place;
use crate::{
    border, pending_text, pokeball, Filter, TrackerApp, ACCENT, CARD, INK, LINE, MUTE, OK, SHADOW,
    WARN,
};

/// `[x, y, ancho, alto, lugares]` en las coordenadas de LivingDex web. Un
/// lugar es un nombre de mapa de la app; también cuenta lo que empieza por
/// "<lugar> " (pisos, casas) o termina en " <lugar>" (su Centro Pokémon…).
type Zone = (f32, f32, f32, f32, &'static [&'static str]);

pub(crate) struct Region {
    pub name: &'static str,
    w: f32,
    h: f32,
    zones: &'static [Zone],
}

const KANTO_ZONES: &[Zone] = &[
    (
        202.,
        555.,
        50.,
        50.,
        &[
            "Pueblo Paleta",
            "Laboratorio del Prof. Oak",
            "Casa de Rojo",
            "Casa de Azul",
        ],
    ),
    (202., 605., 50., 150., &["Ruta 21"]),
    (
        202.,
        755.,
        50.,
        50.,
        &["Isla Canela", "Mansión Pokémon", "Laboratorio Pokémon"],
    ),
    (252., 755., 300., 50., &["Ruta 20"]),
    (353., 755., 50., 50., &["Islas Espuma"]),
    (503., 705., 50., 50., &["Ruta 19", "Casa de la Playa"]),
    (
        503.,
        655.,
        50.,
        50.,
        &[
            "Ciudad Fucsia",
            "Zona Safari",
            "Entrada de la Zona Safari",
            "Casa del Guardián",
        ],
    ),
    (303., 655., 200., 50., &["Ruta 18"]),
    (303., 302., 50., 353., &["Ruta 17"]),
    (303., 252., 150., 50., &["Ruta 16"]),
    (
        453.,
        252.,
        50.,
        50.,
        &[
            "Ciudad Azulona",
            "Centro Comercial Azulona",
            "Mansión Azulona",
            "Casino",
            "Guarida Rocket",
        ],
    ),
    (503., 252., 101., 50., &["Ruta 7"]),
    (
        604.,
        252.,
        50.,
        50.,
        &[
            "Ciudad Azafrán",
            "Silph S.A.",
            "Dojo Karate",
            "Casa del Sr. Psíquico",
            "Casa de Copiona",
        ],
    ),
    (654., 252., 151., 50., &["Ruta 8"]),
    (
        805.,
        252.,
        50.,
        50.,
        &[
            "Pueblo Lavanda",
            "Torre Pokémon",
            "Casa del Sr. Fuji",
            "Casa del Califica-nombres",
            "Torre Radio de Kanto",
        ],
    ),
    (
        604.,
        151.,
        50.,
        101.,
        &[
            "Ruta 5",
            "Camino subterráneo",
            "Camino Subterráneo",
            "Guardería",
        ],
    ),
    (604., 302., 50., 151., &["Ruta 6"]),
    (
        604.,
        453.,
        50.,
        50.,
        &[
            "Ciudad Carmín",
            "S.S. Anne",
            "Muelle de Ciudad Carmín",
            "Club de Fans de Pokémon",
        ],
    ),
    (654., 453., 151., 50., &["Ruta 11", "Cueva Diglett"]),
    (805., 302., 50., 253., &["Ruta 12"]),
    (654., 555., 201., 50., &["Ruta 13"]),
    (654., 605., 50., 100., &["Ruta 14"]),
    (553., 655., 101., 50., &["Ruta 15"]),
    (
        805.,
        151.,
        50.,
        101.,
        &["Ruta 10", "Túnel Roca", "Central Energía"],
    ),
    (654., 101., 201., 50., &["Ruta 9"]),
    (
        604.,
        101.,
        50.,
        50.,
        &["Ciudad Celeste", "Cueva Celeste", "Tienda de bicis"],
    ),
    (604., 0., 50., 101., &["Ruta 24"]),
    (654., 0., 101., 50., &["Ruta 25", "Casa de Bill"]),
    (453., 101., 151., 50., &["Ruta 4"]),
    (403., 101., 50., 50., &["Mt. Moon"]),
    (252., 151., 151., 50., &["Ruta 3"]),
    (353., 101., 50., 50., &["Ruta 3"]),
    (
        202.,
        151.,
        50.,
        50.,
        &["Ciudad Plateada", "Museo de Ciencias"],
    ),
    (202., 251., 50., 151., &["Ruta 2"]),
    (202., 201., 50., 50., &["Bosque Verde"]),
    (202., 403., 50., 50., &["Ciudad Verde"]),
    (202., 453., 50., 101., &["Ruta 1"]),
    (101., 403., 101., 50., &["Ruta 22"]),
    (101., 252., 50., 151., &["Ruta 23"]),
    (101., 201., 50., 51., &["Calle Victoria"]),
    (
        101.,
        101.,
        50.,
        50.,
        &[
            "Meseta Añil",
            "Alto Mando",
            "Sala del Campeón",
            "Hall de la Fama",
        ],
    ),
    // Solo existe en Gen 2 (sin Pokémon en Gen 1, se ve gris).
    (0., 403., 101., 50., &["Ruta 28", "Monte Plateado"]),
];

const JOHTO_ZONES: &[Zone] = &[
    (544., 384., 32., 32., &["Pueblo Primavera"]),
    (416., 384., 128., 32., &["Ruta 29"]),
    (384., 384., 32., 32., &["Ciudad Cerezo"]),
    (384., 256., 32., 128., &["Ruta 30"]),
    (352., 224., 64., 32., &["Ruta 31", "Cueva Oscura"]),
    (320., 224., 32., 32., &["Ciudad Malva", "Torre Bellsprout"]),
    (320., 256., 32., 224., &["Ruta 32"]),
    (288., 288., 32., 32., &["Ruinas Alfa"]),
    (320., 480., 32., 32., &["Cueva Unión"]),
    (288., 480., 32., 32., &["Ruta 33"]),
    (256., 480., 32., 32., &["Pueblo Azalea", "Pozo Slowpoke"]),
    (192., 480., 64., 32., &["Encinar"]),
    (192., 384., 32., 96., &["Ruta 34"]),
    (192., 352., 32., 32., &["Ciudad Trigal", "Torre Radio"]),
    (192., 256., 32., 96., &["Ruta 35"]),
    (192., 224., 32., 32., &["Parque Nacional"]),
    (224., 224., 96., 32., &["Ruta 36"]),
    (256., 192., 32., 32., &["Ruta 37"]),
    (
        256.,
        160.,
        32.,
        32.,
        &["Ciudad Iris", "Torre Quemada", "Torre Hojalata"],
    ),
    (160., 160., 96., 32., &["Ruta 38"]),
    (128., 160., 32., 64., &["Ruta 39"]),
    (
        128.,
        224.,
        32.,
        32.,
        &["Ciudad Olivo", "Faro Olivo", "S.S. Aqua", "Torre Batalla"],
    ),
    (96., 224., 32., 112., &["Ruta 40"]),
    (96., 336., 32., 80., &["Ruta 41"]),
    (96., 352., 32., 32., &["Islas Remolino"]),
    (64., 384., 32., 32., &["Ciudad Orquídea"]),
    (288., 160., 128., 32., &["Ruta 42", "Monte Mortero"]),
    (416., 160., 32., 32., &["Pueblo Caoba"]),
    (416., 128., 32., 32., &["Ruta 43"]),
    (400., 88., 64., 40., &["Lago de la Furia"]),
    (448., 160., 64., 32., &["Ruta 44", "Ruta Helada"]),
    (512., 160., 32., 32., &["Ciudad Endrino"]),
    (512., 128., 32., 32., &["Guarida Dragón"]),
    (512., 192., 32., 96., &["Ruta 45", "Cueva Oscura"]),
    (480., 288., 32., 96., &["Ruta 46"]),
    (576., 384., 48., 32., &["Ruta 27", "Cataratas Tohjo"]),
    (576., 224., 48., 160., &["Ruta 26"]),
];

const KANTO: Region = Region {
    name: "Kanto",
    w: 1008.,
    h: 857.,
    zones: KANTO_ZONES,
};
const JOHTO: Region = Region {
    name: "Johto",
    w: 640.,
    h: 576.,
    zones: JOHTO_ZONES,
};

/// Lugares sin sitio fijo en el mapa (salas de intercambio, errantes…).
#[cfg(test)]
const SKIP: &[&str] = &[
    "Centro Pokémon · 2.ª planta",
    "Centro de intercambio",
    "Coliseo",
];

pub(crate) fn regions(generation: u8) -> &'static [Region] {
    if generation == 1 {
        &[KANTO]
    } else {
        &[JOHTO, KANTO]
    }
}

fn matches(map: &str, place: &str) -> bool {
    map == place
        || map.strip_prefix(place).is_some_and(|r| r.starts_with(' '))
        || map.strip_suffix(place).is_some_and(|r| r.ends_with(' '))
}

fn in_zone(map: &str, z: &Zone) -> bool {
    z.4.iter().any(|p| matches(map, p))
}

/// Si `z` es la zona de `map`: un mapa en dos zonas (Ruta 3 en L, Cueva Oscura
/// con dos entradas) cuenta solo en la primera, para no repetir especies.
fn owns(map: &str, z: &Zone, generation: u8) -> bool {
    // Por valor: las tablas son `const` y su dirección cambia entre usos.
    zone_of(map, generation).is_some_and(|(r, i)| regions(generation)[r].zones[i] == *z)
}

/// La zona (región, índice) de un nombre de mapa.
pub(crate) fn zone_of(map: &str, generation: u8) -> Option<(usize, usize)> {
    regions(generation).iter().enumerate().find_map(|(r, reg)| {
        reg.zones
            .iter()
            .position(|z| in_zone(map, z))
            .map(|i| (r, i))
    })
}

fn pct_color(chance: u8) -> (Color32, Color32) {
    match chance {
        25.. => (
            Color32::from_rgb(0x1f, 0x4d, 0x33),
            Color32::from_rgb(0x9f, 0xe1, 0xcb),
        ),
        10.. => (
            Color32::from_rgb(0x4d, 0x3a, 0x10),
            Color32::from_rgb(0xfa, 0xc7, 0x75),
        ),
        _ => (
            Color32::from_rgb(0x3a, 0x3a, 0x3a),
            Color32::from_gray(0xbb),
        ),
    }
}

impl TrackerApp {
    /// Especies cuyo mejor sitio está en la zona (vistas o no), y ese sitio.
    /// Respeta los filtros.
    fn zone_mons<'a>(&'a self, save: &'a TrackedSave, z: &Zone) -> Vec<(&'a DexEntry, Place)> {
        let mut out: Vec<(&DexEntry, Place)> = save
            .entries
            .iter()
            .filter(|e| self.filter != Filter::Pending && self.visible(e))
            .filter_map(|e| {
                let places = self.places_of(e.dex);
                // Cada especie solo en la zona donde es más probable (también en "Todos").
                places
                    .first()
                    .filter(|p| owns(p.map, z, save.generation))
                    .map(|p| (e, *p))
            })
            .collect();
        out.sort_by_key(|(e, p)| {
            (
                std::cmp::Reverse(if p.chance == 0 { 100 } else { p.chance }),
                e.dex,
            )
        });
        out
    }

    /// Evoluciones pendientes de especies que se consiguen en la zona.
    fn zone_pending<'a>(&'a self, save: &'a TrackedSave, z: &Zone) -> Vec<&'a DexEntry> {
        save.entries
            .iter()
            .filter(|e| self.visible(e))
            .filter(|e| {
                e.pending_from.is_some_and(|f| {
                    self.places_of(f)
                        .first()
                        .is_some_and(|p| owns(p.map, z, save.generation))
                })
            })
            .collect()
    }

    /// Devuelve la especie pulsada (abre su ficha).
    pub(crate) fn mapa_view(&mut self, ui: &mut egui::Ui, save: &TrackedSave) -> Option<u16> {
        let regs = regions(save.generation);
        // Si se está jugando, la zona actual se elige sola al cambiar de mapa.
        let live_map = self
            .play
            .live
            .as_ref()
            .zip(self.play.emu.as_ref().and_then(|e| e.version));
        let here = live_map
            .and_then(|(l, v)| dex_core::live::map_name(l.map, v))
            .and_then(|n| zone_of(n, save.generation));
        if here.is_some() && here != self.map_here {
            self.map_here = here;
            (self.map_region, self.map_zone) = here.unwrap_or_default();
        }
        self.map_region = self.map_region.min(regs.len() - 1);
        let reg = &regs[self.map_region];
        self.map_zone = self.map_zone.min(reg.zones.len() - 1);

        ui.add_space(6.0);
        if regs.len() > 1 {
            ui.horizontal(|ui| {
                for (i, r) in regs.iter().enumerate() {
                    if ui.selectable_label(i == self.map_region, r.name).clicked()
                        && i != self.map_region
                    {
                        self.map_region = i;
                        self.map_zone = 0;
                    }
                }
            });
        }
        let stats: Vec<(usize, usize)> = reg
            .zones
            .iter()
            .map(|z| {
                let ms = self.zone_mons(save, z);
                let done = ms
                    .iter()
                    .filter(|(e, _)| e.status() == Status::Held)
                    .count();
                (ms.len(), done)
            })
            .collect();

        let mut clicked = None;
        let full = ui.available_width();
        let map_w = (full * 0.6).floor();
        ui.horizontal_top(|ui| {
            // ---------- mapa
            ui.vertical(|ui| {
                ui.set_width(map_w);
                let scale = map_w / reg.w;
                let (rect, _) = ui.allocate_exact_size(vec2(map_w, reg.h * scale), Sense::hover());
                let p = ui.painter_at(rect);
                p.rect_filled(rect, 8, CARD);
                let small = reg.zones.iter().map(|z| z.2.min(z.3)).fold(f32::MAX, f32::min);
                for (i, z) in reg.zones.iter().enumerate() {
                    let r = Rect::from_min_size(
                        rect.min + vec2(z.0, z.1) * scale,
                        vec2(z.2, z.3) * scale,
                    )
                    .shrink(2.0);
                    let (n, done) = stats[i];
                    let (fill, stroke) = if i == self.map_zone {
                        (Color32::from_rgb(0x4a, 0x3f, 0x12), ACCENT)
                    } else if n == 0 {
                        (Color32::from_gray(0x33), LINE)
                    } else if done == n {
                        (Color32::from_rgb(0x1f, 0x4d, 0x33), OK)
                    } else {
                        (Color32::from_gray(0x33), WARN)
                    };
                    let city = z.2 == small && z.3 == small;
                    p.rect(r, if city { 6 } else { 3 }, fill, Stroke::new(2.0, stroke), egui::StrokeKind::Inside);
                    let resp = ui.interact(r, ui.scope_id().with(("zona", self.map_region, i)), Sense::click());
                    if resp.clicked() {
                        self.map_zone = i;
                    }
                    resp.on_hover_ui(|ui| {
                        ui.label(RichText::new(z.4.join(" + ")).strong());
                        ui.label(if n == 0 {
                            "Nada que buscar aquí con estos filtros".to_owned()
                        } else {
                            format!("{done}/{n}")
                        });
                    });
                }
                // Nombres de ciudades y pueblos, sobre su cuadro.
                for z in reg.zones {
                    let name = z.4[0];
                    let short = ["Ciudad ", "Pueblo ", "Isla "]
                        .iter()
                        .find_map(|pre| name.strip_prefix(pre));
                    if let Some(short) = short {
                        p.text(
                            rect.min + vec2(z.0 + z.2 / 2.0, z.1) * scale + vec2(0.0, -1.0),
                            Align2::CENTER_BOTTOM,
                            short,
                            FontId::proportional(11.0),
                            MUTE,
                        );
                    }
                }
                ui.label(
                    RichText::new(
                        "Gris: nada que buscar · borde ámbar: te faltan algunos · verde: completa · amarillo: elegida",
                    )
                    .color(MUTE)
                    .small(),
                );
            });

            // ---------- panel de la zona
            ui.vertical(|ui| {
                let z = &reg.zones[self.map_zone];
                let (n, done) = stats[self.map_zone];
                let v = self.dex_version(save.generation);
                let mons = self.zone_mons(save, z);
                let pending = self.zone_pending(save, z);
                ui.label(RichText::new(z.4.join(" + ")).color(ACCENT).size(16.0));
                let mut sub = format!(
                    "{} · donde es más probable · {done}/{n}",
                    crate::play::version_label(v)
                );
                if !pending.is_empty() {
                    sub += &format!(" · {} por evolucionar", pending.len());
                }
                ui.label(RichText::new(sub).color(MUTE).small());
                ui.add_space(4.0);
                if mons.is_empty() && pending.is_empty() {
                    ui.label(RichText::new("Nada que buscar aquí con estos filtros.").color(MUTE));
                }
                for (e, place) in &mons {
                    if self.zone_row(ui, e, &short_place(place), place.chance) {
                        clicked = Some(e.dex);
                    }
                }
                for e in &pending {
                    if self.zone_row(ui, e, &pending_text(e), 0) {
                        clicked = Some(e.dex);
                    }
                }
            });
        });
        clicked
    }

    /// Una fila del panel de zona; devuelve si se pulsó.
    fn zone_row(&self, ui: &mut egui::Ui, e: &DexEntry, line: &str, chance: u8) -> bool {
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 44.0), Sense::click());
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(rect, 6, crate::HOVER);
        }
        p.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, Color32::from_gray(0x33)),
        );
        let spr = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(40.0, 40.0));
        self.paint_sprite(ui, e, spr, 1.0);
        let name_color = if e.pending_from.is_some() {
            SHADOW
        } else {
            INK
        };
        p.text(
            rect.min + vec2(48.0, 6.0),
            Align2::LEFT_TOP,
            e.name,
            FontId::proportional(14.0),
            name_color,
        );
        let mut job = egui::text::LayoutJob::single_section(
            line.to_owned(),
            egui::TextFormat::simple(FontId::proportional(11.0), MUTE),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(w - 48.0 - 70.0);
        p.galley(rect.min + vec2(48.0, 24.0), p.layout_job(job), MUTE);
        let mut right = rect.right() - 6.0;
        if e.status() == Status::Held {
            pokeball(p, pos2(right - 7.0, rect.center().y), 7.0, true);
            right -= 20.0;
        } else {
            p.circle_stroke(
                pos2(right - 7.0, rect.center().y),
                6.0,
                Stroke::new(1.5, border(e)),
            );
            right -= 20.0;
        }
        if chance > 0 {
            let (bg, fg) = pct_color(chance);
            let g = p.layout_no_wrap(format!("{chance} %"), FontId::proportional(11.0), fg);
            let r = Rect::from_min_size(
                pos2(right - g.size().x - 10.0, rect.center().y - 9.0),
                vec2(g.size().x + 10.0, 18.0),
            );
            p.rect_filled(r, 4, bg);
            p.galley(r.min + vec2(5.0, 2.0), g, fg);
        }
        let clicked = resp.clicked();
        let v = self.places.as_ref().map(|p| p.0);
        resp.on_hover_ui(|ui| crate::details(ui, e, v));
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dex_core::live::{places, Version};

    /// Todo lugar donde se consigue algo cae en alguna zona del mapa.
    #[test]
    fn every_place_is_on_the_map() {
        for (generation, versions) in [
            (1, &[Version::Red, Version::Blue, Version::Yellow][..]),
            (2, &[Version::Gold, Version::Silver, Version::Crystal][..]),
        ] {
            let mut missing: Vec<&str> = Vec::new();
            for &v in versions {
                for dex in 1..=251 {
                    for p in places(dex, v) {
                        if !SKIP.contains(&p.map)
                            && zone_of(p.map, generation).is_none()
                            && !missing.contains(&p.map)
                        {
                            missing.push(p.map);
                        }
                    }
                }
            }
            assert!(missing.is_empty(), "Gen {generation}: {missing:?}");
            // Cada especie sale en una sola zona: su mejor sitio no cae en dos.
            for &v in versions {
                for dex in 1..=251 {
                    if let Some(p) = places(dex, v).first() {
                        let n = regions(generation)
                            .iter()
                            .flat_map(|r| r.zones)
                            .filter(|z| owns(p.map, z, generation))
                            .count();
                        let want = usize::from(zone_of(p.map, generation).is_some());
                        assert_eq!(n, want, "{v:?} #{dex} {}", p.map);
                    }
                }
            }
        }
        assert!(matches("Mt. Moon · piso 1", "Mt. Moon"));
        assert!(matches("Centro Pokémon de Mt. Moon", "Mt. Moon"));
        assert!(!matches("Ruta 20", "Ruta 2"));
        assert!(matches("Ruta 2 (casa)", "Ruta 2"));
    }
}
