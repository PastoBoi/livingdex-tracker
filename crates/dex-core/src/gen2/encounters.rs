//! Gen 2 wild encounters per map (grass/cave by time of day, surf, rods), for
//! the DexNav-style panel. Tables in the generated `encounters_data.rs`.
//! Not covered: headbutt trees, Rock Smash, swarms, Bug-Catching Contest.

use super::encounters_data::{CRYSTAL, GOLD, SILVER};
use super::live::TimeOfDay;
use crate::gen1::encounters::{Encounter, Method};

/// `(map group, map number, Spanish landmark name, encounters)`, sorted by map.
pub(super) type MapInfo = (u8, u8, &'static str, &'static [Timed]);

/// An encounter plus the times of day it happens (1 morning, 2 day, 4 night).
pub(super) struct Timed {
    times: u8,
    enc: Encounter,
}

pub(super) const fn w(method: Method, times: u8, dex: u16, min: u8, max: u8, chance: u8) -> Timed {
    Timed {
        times,
        enc: Encounter {
            method,
            dex,
            min_level: min,
            max_level: max,
            chance,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Version {
    Gold,
    Silver,
    Crystal,
}

impl Version {
    pub fn other(self) -> Option<Self> {
        match self {
            Version::Gold => Some(Version::Silver),
            Version::Silver => Some(Version::Gold),
            Version::Crystal => None,
        }
    }

    fn table(self) -> &'static [MapInfo] {
        match self {
            Version::Gold => GOLD,
            Version::Silver => SILVER,
            Version::Crystal => CRYSTAL,
        }
    }
}

fn info(map: (u8, u8), version: Version) -> Option<&'static MapInfo> {
    let t = version.table();
    t.binary_search_by_key(&map, |m| (m.0, m.1))
        .ok()
        .map(|i| &t[i])
}

/// Spanish name of the map's area (its landmark), e.g. "Ruta 29".
pub fn map_name(map: (u8, u8), version: Version) -> Option<&'static str> {
    info(map, version).map(|m| m.2).filter(|n| !n.is_empty())
}

/// Wild encounters on `map` at `time`, most common first per method.
pub fn encounters(map: (u8, u8), version: Version, time: TimeOfDay) -> Vec<Encounter> {
    let bit = match time {
        TimeOfDay::Morning => 1,
        TimeOfDay::Day => 2,
        TimeOfDay::Night => 4,
    };
    let mut out: Vec<Encounter> = info(map, version)
        .map_or(&[][..], |m| m.3)
        .iter()
        .filter(|t| t.times & bit != 0)
        .map(|t| t.enc)
        .collect();
    out.sort_by_key(|e| (e.method, std::cmp::Reverse(e.chance)));
    out
}

/// Every `(landmark name, times of day, encounter)` of species `dex`.
pub fn places(dex: u16, version: Version) -> Vec<(&'static str, u8, Encounter)> {
    version
        .table()
        .iter()
        .filter(|m| !m.2.is_empty())
        .flat_map(|m| {
            m.3.iter()
                .filter(move |t| t.enc.dex == dex)
                .map(move |t| (m.2, t.times, t.enc))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_29_changes_with_time_and_tables_are_sorted() {
        for v in [Version::Gold, Version::Silver, Version::Crystal] {
            let t = v.table();
            assert!(t.windows(2).all(|p| (p[0].0, p[0].1) < (p[1].0, p[1].1)));
        }
        // Route 29 is map (24, 3) in Gold / Silver.
        let route29 = (24, 3);
        assert_eq!(map_name(route29, Version::Gold), Some("Ruta 29"));
        let day = encounters(route29, Version::Gold, TimeOfDay::Day);
        let night = encounters(route29, Version::Gold, TimeOfDay::Night);
        assert!(day.iter().any(|e| e.dex == 16)); // Pidgey
        assert!(night.iter().any(|e| e.dex == 163)); // Hoothoot
        assert!(!day.iter().any(|e| e.dex == 163));
        assert!(day.iter().any(|e| e.method == Method::Headbutt));
        for list in [day, night] {
            let grass = list.iter().filter(|e| e.method == Method::Grass);
            let sum: u32 = grass.map(|e| u32::from(e.chance)).sum();
            assert!((99..=101).contains(&sum), "{sum}");
        }
    }

    #[test]
    fn version_exclusive_legendary_levels() {
        let lugia = |v: Version| {
            v.table()
                .iter()
                .flat_map(|m| m.3)
                .find(|t| t.enc.method == Method::Static && t.enc.dex == 249)
                .map(|t| t.enc.min_level)
        };
        assert_eq!(lugia(Version::Gold), Some(70));
        assert_eq!(lugia(Version::Silver), Some(40));
        assert_eq!(lugia(Version::Crystal), Some(60));
    }
}
