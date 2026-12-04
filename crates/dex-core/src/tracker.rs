//! Generation-agnostic tracking model consumed by the UI.

use std::fmt;

/// Catch status of one species in a save.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// Currently in the party, a PC box, or the Day Care.
    Held,
    /// Pokédex "owned" flag set, but not currently held.
    Registered,
    /// Not owned (may still be seen; see [`DexEntry::seen`]).
    Missing,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Held => "Held",
            Status::Registered => "Registered, not held",
            Status::Missing => "Missing",
        }
    }
}

/// Where a held Pokémon is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Location {
    Party,
    /// 1-based PC box number.
    Box(u8),
    DayCare,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Location::Party => write!(f, "Party"),
            Location::Box(n) => write!(f, "Box {n}"),
            Location::DayCare => write!(f, "Day Care"),
        }
    }
}

/// One held Pokémon instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldMon {
    pub location: Location,
    pub nickname: String,
    pub level: u8,
    /// Unown's letter (Gen 2, from its DVs); `None` for every other species.
    pub form: Option<char>,
    /// Shiny (Gen 2, from its DVs); always false in Gen 1.
    pub shiny: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DexEntry {
    pub dex: u16,
    pub name: &'static str,
    pub seen: bool,
    pub owned: bool,
    pub held: Vec<HeldMon>,
    /// Not held, but a spare copy of this held species (you have two or
    /// more) can evolve into it: "evolución pendiente".
    pub pending_from: Option<u16>,
}

impl DexEntry {
    pub fn status(&self) -> Status {
        if !self.held.is_empty() {
            Status::Held
        } else if self.owned {
            Status::Registered
        } else {
            Status::Missing
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayTime {
    pub hours: u16,
    pub minutes: u8,
    pub seconds: u8,
}

/// A parsed save, reduced to what the tracker needs.
#[derive(Debug, Clone)]
pub struct TrackedSave {
    pub generation: u8,
    pub game: &'static str,
    pub trainer: String,
    pub trainer_id: u16,
    pub badges: u8,
    pub play_time: PlayTime,
    /// One entry per species of the generation, ordered by dex number.
    pub entries: Vec<DexEntry>,
    /// Non-fatal problems (e.g. a PC bank checksum mismatch).
    pub warnings: Vec<Warning>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Summary {
    pub total: usize,
    pub held: usize,
    pub registered: usize,
    pub missing: usize,
    pub seen: usize,
    pub owned: usize,
    /// Held, but the Pokédex "owned" flag is not set (usually an edited save).
    pub held_unregistered: usize,
    /// Not held, but reachable by evolving a spare copy you hold.
    pub pending: usize,
}

impl TrackedSave {
    pub fn summary(&self) -> Summary {
        let mut s = Summary {
            total: self.entries.len(),
            ..Default::default()
        };
        for e in &self.entries {
            match e.status() {
                Status::Held => s.held += 1,
                Status::Registered => s.registered += 1,
                Status::Missing => s.missing += 1,
            }
            s.seen += usize::from(e.seen);
            s.owned += usize::from(e.owned);
            s.held_unregistered += usize::from(!e.held.is_empty() && !e.owned);
            s.pending += usize::from(e.pending_from.is_some());
        }
        s
    }
}

/// Non-fatal problem found while parsing. The UI renders these in its own language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// A PC bank's checksum doesn't match (common in tool-edited saves). Boxes were still read.
    BankChecksum { first_box: u8, last_box: u8 },
    /// A party/box count byte was out of range; that list was skipped.
    InvalidCount(Location),
    /// The current-box index is out of range (0-based value as stored).
    CurrentBoxOutOfRange(u8),
    /// This many glitch / MissingNo. Pokémon were ignored.
    GlitchIgnored(usize),
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Warning::BankChecksum { first_box, last_box } => write!(
                f,
                "Boxes {first_box}-{last_box}: PC bank checksum doesn't match (often a sign the save was edited by a tool); the boxes were still read"
            ),
            Warning::InvalidCount(loc) => write!(f, "{loc}: invalid Pokémon count, skipped"),
            Warning::CurrentBoxOutOfRange(i) => write!(f, "current box index {i} is out of range"),
            Warning::GlitchIgnored(n) => write!(f, "{n} glitch/MissingNo. Pokémon ignored"),
        }
    }
}

/// Sets `pending_from`: each held species keeps one copy; every extra copy can
/// become one missing (not held) species further down its evolution line,
/// nearest stage first (2 Bulbasaur → Ivysaur pending; 3 → Venusaur too).
pub(crate) fn mark_pending(entries: &mut [DexEntry]) {
    use crate::species::EVOLVES_FROM;
    let n = entries.len() as u16;
    for base in 1..=n {
        let mut spare = entries[usize::from(base) - 1].held.len().saturating_sub(1);
        let mut line = vec![base];
        let mut k = 0;
        while k < line.len() && spare > 0 {
            let parent = line[k];
            k += 1;
            for child in (1..=n).filter(|&c| EVOLVES_FROM[usize::from(c) - 1] == parent) {
                line.push(child);
                let e = &mut entries[usize::from(child) - 1];
                if spare > 0 && e.held.is_empty() && e.pending_from.is_none() {
                    e.pending_from = Some(base);
                    spare -= 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod pending_tests {
    use super::*;

    fn dex(held: &[(u16, usize)]) -> Vec<DexEntry> {
        let mut v: Vec<DexEntry> = (1..=251)
            .map(|d| DexEntry {
                dex: d,
                name: "",
                seen: false,
                owned: false,
                held: Vec::new(),
                pending_from: None,
            })
            .collect();
        for &(d, count) in held {
            let mon = HeldMon {
                location: Location::Box(1),
                nickname: String::new(),
                level: 5,
                form: None,
                shiny: false,
            };
            v[usize::from(d) - 1].held = vec![mon; count];
        }
        mark_pending(&mut v);
        v
    }

    fn pending(v: &[DexEntry]) -> Vec<(u16, u16)> {
        v.iter()
            .filter_map(|e| Some((e.dex, e.pending_from?)))
            .collect()
    }

    #[test]
    fn spare_copies_fill_the_line_nearest_first() {
        assert_eq!(pending(&dex(&[(1, 1)])), []);
        assert_eq!(pending(&dex(&[(1, 2)])), [(2, 1)]);
        assert_eq!(pending(&dex(&[(1, 3)])), [(2, 1), (3, 1)]);
        // Ivysaur already held: the spare Bulbasaur goes to Venusaur.
        assert_eq!(pending(&dex(&[(1, 2), (2, 1)])), [(3, 1)]);
        // Eevee branches: two spares, first two evolutions in dex order.
        assert_eq!(pending(&dex(&[(133, 3)])), [(134, 133), (135, 133)]);
        // Pichu → Pikachu → Raichu.
        assert_eq!(pending(&dex(&[(172, 2), (25, 1)])), [(26, 172)]);
        // Gen 1 only has 151 entries: Golbat's Crobat is out of range.
        let mut gen1: Vec<DexEntry> = dex(&[])[..151].to_vec();
        gen1[41].held = dex(&[(42, 2)])[41].held.clone();
        mark_pending(&mut gen1);
        assert!(gen1.iter().all(|e| e.pending_from.is_none()));
    }
}
