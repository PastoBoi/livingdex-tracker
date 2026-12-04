//! Gen 1 (Red / Blue) wild encounters per map, for the DexNav-style zone panel.
//!
//! The tables live in the generated `encounters_data.rs` (see CLAUDE.md).

use super::encounters_data::{BLUE, MAP_COUNT, MAP_NAMES, RED};
use super::encounters_yellow::YELLOW;

/// Yellow-only map (id $F8), after the 248 maps Red / Blue share.
const SUMMER_BEACH_HOUSE: u8 = 0xF8;

/// How a wild Pokémon is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Method {
    /// Tall grass (routes, Viridian Forest, Safari Zone).
    Grass,
    /// Walking inside a cave or building.
    Cave,
    Surf,
    OldRod,
    GoodRod,
    SuperRod,
    /// Gen 2 trees (common trees for this trainer ID).
    Headbutt,
    /// Gen 2 rare trees: which ones depends on the trainer ID (see `gen2::trees`).
    HeadbuttRare,
    /// Gen 2 breakable rocks.
    RockSmash,
    /// Gen 2 swarms (on the days a swarm is reported).
    Swarm,
    /// Gen 2 Bug-Catching Contest.
    BugContest,
    /// Gen 2 roaming legendaries that can pass through this route.
    Roaming,
    /// One-off battle (legendaries, Snorlax…). `chance` is 0.
    Static,
    /// Given by someone (gifts, eggs, fossils). `chance` is 0.
    Gift,
    /// Bought with Game Corner coins. `chance` is 0.
    Prize,
    /// In-game trade; `dex` is the Pokémon you receive. `chance` and levels are 0.
    Trade,
}

impl Method {
    pub const ALL: [Method; 16] = [
        Method::Grass,
        Method::Cave,
        Method::Surf,
        Method::OldRod,
        Method::GoodRod,
        Method::SuperRod,
        Method::Headbutt,
        Method::HeadbuttRare,
        Method::RockSmash,
        Method::Swarm,
        Method::BugContest,
        Method::Roaming,
        Method::Static,
        Method::Gift,
        Method::Prize,
        Method::Trade,
    ];
}

/// One species available on a map by one method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encounter {
    pub method: Method,
    /// National dex number.
    pub dex: u16,
    pub min_level: u8,
    pub max_level: u8,
    /// Percentage of encounters of this method on this map.
    pub chance: u8,
}

pub(super) const fn e(
    method: Method,
    dex: u16,
    min_level: u8,
    max_level: u8,
    chance: u8,
) -> Encounter {
    Encounter {
        method,
        dex,
        min_level,
        max_level,
        chance,
    }
}

/// Game version, for version-exclusive wild Pokémon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Version {
    Red,
    Blue,
    Yellow,
}

impl Version {
    /// Detect the version from the ROM header title (0x134..), e.g. `POKEMON RED`.
    /// Anything else returns `None`.
    pub fn from_rom_title(title: &str) -> Option<Self> {
        match title.trim_end_matches('\0').trim() {
            "POKEMON RED" => Some(Version::Red),
            "POKEMON BLUE" => Some(Version::Blue),
            "POKEMON YELLOW" => Some(Version::Yellow),
            _ => None,
        }
    }

    /// The paired version with exclusives (Red ↔ Blue). Yellow has none.
    pub fn other(self) -> Option<Self> {
        match self {
            Version::Red => Some(Version::Blue),
            Version::Blue => Some(Version::Red),
            Version::Yellow => None,
        }
    }
}

/// Spanish name of a map, or `None` for unused / out-of-range ids.
pub fn map_name(map: u8) -> Option<&'static str> {
    if map == SUMMER_BEACH_HOUSE {
        return Some("Casa de la Playa");
    }
    MAP_NAMES
        .get(usize::from(map))
        .copied()
        .filter(|n| !n.is_empty())
}

/// Wild encounters on `map` in `version`, in table order (most common first per method).
pub fn encounters(map: u8, version: Version) -> &'static [Encounter] {
    let table = match version {
        Version::Red => &RED,
        Version::Blue => &BLUE,
        Version::Yellow => &YELLOW,
    };
    table.get(usize::from(map)).copied().unwrap_or(&[])
}

/// Static battles, gifts, fossils, Game Corner prizes and trades on `map`.
pub fn specials(map: u8, version: Version) -> &'static [Encounter] {
    let table = match version {
        Version::Red => super::specials_data::RED,
        Version::Blue => super::specials_data::BLUE,
        Version::Yellow => super::specials_data::YELLOW,
    };
    table
        .binary_search_by_key(&map, |m| m.0)
        .map_or(&[], |i| table[i].1)
}

/// Species found on `map` only in the other version (by any method), deduplicated.
/// Every `(map name, encounter)` of species `dex`, wild and special.
pub fn places(dex: u16, version: Version) -> Vec<(&'static str, Encounter)> {
    (0..=u8::MAX)
        .filter_map(|m| Some((m, map_name(m)?)))
        .flat_map(|(m, name)| {
            encounters(m, version)
                .iter()
                .chain(specials(m, version))
                .filter(move |e| e.dex == dex)
                .map(move |e| (name, *e))
        })
        .collect()
}

pub fn other_version_only(map: u8, version: Version) -> Vec<Encounter> {
    let Some(other) = version.other() else {
        return Vec::new();
    };
    let here = encounters(map, version);
    let mut out: Vec<Encounter> = Vec::new();
    for enc in encounters(map, other) {
        if !here.iter().any(|h| h.dex == enc.dex) && !out.iter().any(|o| o.dex == enc.dex) {
            out.push(*enc);
        }
    }
    out
}

#[allow(dead_code)]
const _: () = assert!(MAP_COUNT == 248);

#[cfg(test)]
mod tests {
    use super::*;

    const ROUTE_1: u8 = 0x0C;
    const ROUTE_22: u8 = 0x21;
    const VIRIDIAN_FOREST: u8 = 0x33;
    const PALLET_TOWN: u8 = 0x00;

    fn dexes(map: u8, v: Version, m: Method) -> Vec<u16> {
        encounters(map, v)
            .iter()
            .filter(|e| e.method == m)
            .map(|e| e.dex)
            .collect()
    }

    #[test]
    fn names() {
        assert_eq!(map_name(PALLET_TOWN), Some("Pueblo Paleta"));
        assert_eq!(map_name(ROUTE_22), Some("Ruta 22"));
        assert_eq!(map_name(VIRIDIAN_FOREST), Some("Bosque Verde"));
        assert_eq!(map_name(0x0B), None); // unused
        assert_eq!(map_name(0xFF), None);
    }

    #[test]
    fn route_1_is_pidgey_and_rattata() {
        assert_eq!(dexes(ROUTE_1, Version::Red, Method::Grass), vec![16, 19]);
        assert_eq!(dexes(ROUTE_1, Version::Blue, Method::Grass), vec![16, 19]);
        assert!(encounters(PALLET_TOWN, Version::Red)
            .iter()
            .all(|e| e.method != Method::Grass));
    }

    #[test]
    fn chances_add_up_per_method() {
        for map in 0..=255u8 {
            for v in [Version::Red, Version::Blue] {
                for m in Method::ALL {
                    let total: u32 = encounters(map, v)
                        .iter()
                        .filter(|e| e.method == m)
                        .map(|e| u32::from(e.chance))
                        .sum();
                    assert!(
                        total == 0 || (98..=102).contains(&total),
                        "{map:#x} {m:?} {total}"
                    );
                }
            }
        }
    }

    #[test]
    fn version_exclusives_route_22() {
        // Nidoran♂ is the common one in Red, Nidoran♀ in Blue; both exist in both.
        let red = encounters(ROUTE_22, Version::Red);
        let blue = encounters(ROUTE_22, Version::Blue);
        let chance = |t: &[Encounter], d| t.iter().find(|e| e.dex == d).unwrap().chance;
        assert!(chance(red, 32) > chance(red, 29));
        assert!(chance(blue, 29) > chance(blue, 32));
        assert!(other_version_only(ROUTE_22, Version::Red).is_empty());
        // Route 22 has water: all three rods.
        assert_eq!(dexes(ROUTE_22, Version::Red, Method::OldRod), vec![129]);
        assert_eq!(
            dexes(ROUTE_22, Version::Red, Method::SuperRod),
            vec![118, 60]
        );
    }

    #[test]
    fn viridian_forest_exclusives() {
        // Red: Weedle line common; Blue: Caterpie line common. Pikachu in both.
        let red = dexes(VIRIDIAN_FOREST, Version::Red, Method::Grass);
        assert_eq!(red[0], 13);
        assert!(red.contains(&25));
        let blue = dexes(VIRIDIAN_FOREST, Version::Blue, Method::Grass);
        assert_eq!(blue[0], 10);
    }

    #[test]
    fn route_4_ekans_vs_sandshrew() {
        // Route 4: Ekans only in Red, Sandshrew only in Blue.
        const ROUTE_4: u8 = 0x0F;
        let only_blue = other_version_only(ROUTE_4, Version::Red);
        assert!(only_blue.iter().any(|e| e.dex == 27), "{only_blue:?}");
        assert!(!only_blue.iter().any(|e| e.dex == 23));
    }

    #[test]
    fn rom_titles() {
        assert_eq!(Version::from_rom_title("POKEMON RED"), Some(Version::Red));
        assert_eq!(
            Version::from_rom_title("POKEMON BLUE\0\0\0"),
            Some(Version::Blue)
        );
        assert_eq!(
            Version::from_rom_title("POKEMON YELLOW"),
            Some(Version::Yellow)
        );
        assert_eq!(Version::from_rom_title("POKEMON GREEN"), None);
    }

    #[test]
    fn yellow_tables() {
        // Yellow: Route 1 is Pidgey / Rattata; no version exclusives.
        assert_eq!(dexes(ROUTE_1, Version::Yellow, Method::Grass), vec![16, 19]);
        assert!(other_version_only(ROUTE_22, Version::Yellow).is_empty());
        // Super Rod slots are 40 / 30 / 20 / 10 %.
        let rod: u32 = encounters(ROUTE_22, Version::Yellow)
            .iter()
            .filter(|e| e.method == Method::SuperRod)
            .map(|e| u32::from(e.chance))
            .sum();
        assert_eq!(rod, 100);
        assert_eq!(map_name(SUMMER_BEACH_HOUSE), Some("Casa de la Playa"));
        assert!(encounters(SUMMER_BEACH_HOUSE, Version::Yellow).is_empty());
    }
}
