//! Live mode for any supported game: one entry point over `gen1::live` and
//! `gen2::live`, so the app doesn't care which generation is running.

use crate::gen1::encounters::{self as enc1, Encounter};
use crate::gen2::{self, encounters as enc2};
use crate::tracker::TrackedSave;

pub use crate::gen2::live::TimeOfDay;

/// Work RAM view the snapshot needs: 0x2000 bytes from 0xC000 (on CGB, bank 0
/// then bank 1).
pub const WRAM_START: u16 = 0xC000;
pub const WRAM_SIZE: usize = 0x2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Version {
    Red,
    Blue,
    Yellow,
    Gold,
    Silver,
    Crystal,
}

/// A map id: Gen 1 maps are numbered, Gen 2 maps are `(group, number)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Map {
    Gen1(u8),
    Gen2(u8, u8),
}

#[derive(Debug, Clone)]
pub struct LiveState {
    pub map: Map,
    /// Gen 2 only.
    pub time: Option<TimeOfDay>,
    pub save: TrackedSave,
}

enum V {
    One(enc1::Version),
    Two(enc2::Version),
}

impl Version {
    /// From the ROM header title (0x134..), e.g. `POKEMON RED`, `PM_CRYSTAL`.
    pub fn from_rom_title(title: &str) -> Option<Self> {
        let t = title.trim_end_matches('\0').trim();
        if let Some(v) = enc1::Version::from_rom_title(t) {
            return Some(match v {
                enc1::Version::Red => Version::Red,
                enc1::Version::Blue => Version::Blue,
                enc1::Version::Yellow => Version::Yellow,
            });
        }
        // GS titles carry the game code after the name ("POKEMON_GLDAAUE").
        [
            ("POKEMON_GLD", Version::Gold),
            ("POKEMON_SLV", Version::Silver),
            ("PM_CRYSTAL", Version::Crystal),
        ]
        .into_iter()
        .find(|(p, _)| t.starts_with(p))
        .map(|(_, v)| v)
    }

    fn split(self) -> V {
        match self {
            Version::Red => V::One(enc1::Version::Red),
            Version::Blue => V::One(enc1::Version::Blue),
            Version::Yellow => V::One(enc1::Version::Yellow),
            Version::Gold => V::Two(enc2::Version::Gold),
            Version::Silver => V::Two(enc2::Version::Silver),
            Version::Crystal => V::Two(enc2::Version::Crystal),
        }
    }

    /// The paired version with exclusives (Red ↔ Blue, Gold ↔ Silver).
    pub fn other(self) -> Option<Self> {
        match self {
            Version::Red => Some(Version::Blue),
            Version::Blue => Some(Version::Red),
            Version::Gold => Some(Version::Silver),
            Version::Silver => Some(Version::Gold),
            Version::Yellow | Version::Crystal => None,
        }
    }

    /// Gen 2 games run in Game Boy Color mode.
    pub fn is_color(self) -> bool {
        self.gen2().is_some()
    }

    /// The Gen 2 save layout of this version, if it is a Gen 2 game.
    pub fn gen2(self) -> Option<gen2::Game> {
        match self.split() {
            V::Two(enc2::Version::Crystal) => Some(gen2::Game::Crystal),
            V::Two(_) => Some(gen2::Game::GoldSilver),
            V::One(_) => None,
        }
    }
}

pub fn snapshot(sram: &[u8], wram: &[u8], version: Version) -> Option<LiveState> {
    match version.split() {
        V::One(v) => crate::gen1::live::snapshot(sram, wram, v).map(|s| LiveState {
            map: Map::Gen1(s.map),
            time: None,
            save: s.save,
        }),
        V::Two(_) => {
            let game = version.gen2()?;
            gen2::live::snapshot(sram, wram, game).map(|s| LiveState {
                map: Map::Gen2(s.map.0, s.map.1),
                time: Some(s.time),
                save: s.save,
            })
        }
    }
}

pub fn map_name(map: Map, version: Version) -> Option<&'static str> {
    match (map, version.split()) {
        (Map::Gen1(m), V::One(_)) => enc1::map_name(m),
        (Map::Gen2(g, n), V::Two(v)) => enc2::map_name((g, n), v),
        _ => None,
    }
}

/// Wild encounters on `map` (at `time`, for Gen 2), most common first per method.
pub fn encounters(map: Map, version: Version, time: Option<TimeOfDay>) -> Vec<Encounter> {
    match (map, version.split()) {
        (Map::Gen1(m), V::One(v)) => enc1::encounters(m, v)
            .iter()
            .chain(enc1::specials(m, v))
            .copied()
            .collect(),
        (Map::Gen2(g, n), V::Two(v)) => enc2::encounters((g, n), v, time.unwrap_or(TimeOfDay::Day)),
        _ => Vec::new(),
    }
}

/// One place where a species can be found, merged over a map's floors and
/// times of day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub map: &'static str,
    pub method: enc1::Method,
    pub min_level: u8,
    pub max_level: u8,
    /// Best chance on any floor / time; 0 = scripted (gift, static, trade…).
    pub chance: u8,
    /// Gen 2 times of day (1 morning, 2 day, 4 night); 7 = any time.
    pub times: u8,
}

/// Where species `dex` can be found in `version`: one entry per map name and
/// method, best first, ranked like the LivingDex web tracker: Game Corner,
/// in-game trades and the Safari Zone last (in that order of penalty), then
/// the highest chance (gifts and static battles count as 100 %), and on a tie
/// the ones without a special method (headbutt, Rock Smash, swarm, contest).
pub fn places(dex: u16, version: Version) -> Vec<Place> {
    let raw: Vec<(&'static str, u8, Encounter)> = match version.split() {
        V::One(v) => enc1::places(dex, v)
            .into_iter()
            .map(|(m, e)| (m, 7, e))
            .collect(),
        V::Two(v) => enc2::places(dex, v),
    };
    let mut out: Vec<Place> = Vec::new();
    for (map, times, e) in raw {
        match out
            .iter_mut()
            .find(|p| p.map == map && p.method == e.method)
        {
            Some(p) => {
                p.min_level = p.min_level.min(e.min_level);
                p.max_level = p.max_level.max(e.max_level);
                p.chance = p.chance.max(e.chance);
                p.times |= times;
            }
            None => out.push(Place {
                map,
                method: e.method,
                min_level: e.min_level,
                max_level: e.max_level,
                chance: e.chance,
                times,
            }),
        }
    }
    out.sort_by_key(|p| {
        use enc1::Method::*;
        let penalty = match p.method {
            Prize => 3,
            Trade => 2,
            _ if p.map.contains("Safari") => 1,
            _ => 0,
        };
        let chance = if p.chance == 0 { 100 } else { p.chance };
        let special = matches!(
            p.method,
            Headbutt | HeadbuttRare | RockSmash | Swarm | BugContest
        );
        (penalty, std::cmp::Reverse(chance), special, p.method)
    });
    out
}

/// Species found on `map` only in the other version (by any method), deduplicated.
pub fn other_version_only(map: Map, version: Version, time: Option<TimeOfDay>) -> Vec<Encounter> {
    let Some(other) = version.other() else {
        return Vec::new();
    };
    let here = encounters(map, version, time);
    let mut out: Vec<Encounter> = Vec::new();
    for e in encounters(map, other, time) {
        if !here.iter().any(|h| h.dex == e.dex) && !out.iter().any(|o| o.dex == e.dex) {
            out.push(e);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gen1_specials_join_the_wild_list() {
        // Cerulean Cave B1F ($E3): Mewtwo lv 70 next to the wild ones.
        let list = encounters(Map::Gen1(0xE3), Version::Red, None);
        assert!(list
            .iter()
            .any(|e| e.dex == 150 && e.method == enc1::Method::Static && e.min_level == 70));
        assert!(list.iter().any(|e| e.method == enc1::Method::Cave));
        // Oak's Lab ($28): starters in Red, Pikachu in Yellow.
        let lab = |v| {
            encounters(Map::Gen1(0x28), v, None)
                .iter()
                .map(|e| e.dex)
                .collect::<Vec<_>>()
        };
        assert_eq!(lab(Version::Red), [1, 4, 7]);
        assert_eq!(lab(Version::Yellow), [25]);
    }

    #[test]
    fn places_merge_floors_and_times() {
        // Mewtwo: one static place in Red, none in the wild.
        let mewtwo = places(150, Version::Red);
        assert_eq!(mewtwo.len(), 1);
        assert_eq!(
            (mewtwo[0].method, mewtwo[0].chance),
            (enc1::Method::Static, 0)
        );
        // Hoothoot (Gold): night-only grass, never by day.
        let hoot = places(163, Version::Gold);
        assert!(hoot
            .iter()
            .any(|p| p.method == enc1::Method::Grass && p.times == 4));
        // Pikachu (Red): Power Plant 25 % before Viridian Forest 5 %.
        assert_eq!(places(25, Version::Red)[0].map, "Central Energía");
        // Eevee (Red): the Celadon gift comes first.
        assert_eq!(places(133, Version::Red)[0].method, enc1::Method::Gift);
        // Each (map, method) appears once.
        for v in [Version::Blue, Version::Crystal] {
            for dex in 1..=251 {
                let ps = places(dex, v);
                for (i, p) in ps.iter().enumerate() {
                    assert!(!ps[i + 1..]
                        .iter()
                        .any(|q| q.map == p.map && q.method == p.method));
                }
            }
        }
    }

    #[test]
    fn versions_from_header_titles() {
        assert_eq!(Version::from_rom_title("POKEMON RED"), Some(Version::Red));
        assert_eq!(
            Version::from_rom_title("POKEMON_GLDAAUE"),
            Some(Version::Gold)
        );
        assert_eq!(
            Version::from_rom_title("POKEMON_SLVAAXE"),
            Some(Version::Silver)
        );
        assert_eq!(
            Version::from_rom_title("PM_CRYSTAL"),
            Some(Version::Crystal)
        );
        assert_eq!(Version::from_rom_title("TETRIS"), None);
    }

    #[test]
    fn silver_only_species_show_in_gold_national_park() {
        let park = (1..=30u8)
            .flat_map(|g| (1..=60u8).map(move |n| Map::Gen2(g, n)))
            .find(|&m| {
                map_name(m, Version::Gold) == Some("Parque Nacional")
                    && !encounters(m, Version::Gold, Some(TimeOfDay::Day)).is_empty()
            })
            .expect("National Park");
        let only_silver = other_version_only(park, Version::Gold, Some(TimeOfDay::Morning));
        assert!(only_silver.iter().any(|e| e.dex == 13)); // Weedle
    }
}
