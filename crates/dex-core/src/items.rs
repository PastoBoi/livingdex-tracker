//! Evolution items: which step of an evolution line needs one, and where each
//! game has them. Data in the generated `items_data.rs`.

use crate::live::Version;
use crate::species::EVOLVES_FROM;

mod items_data;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    MoonStone,
    FireStone,
    ThunderStone,
    WaterStone,
    LeafStone,
    SunStone,
    KingsRock,
    MetalCoat,
    DragonScale,
    UpGrade,
}

/// How a species evolves from its pre-evolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evo {
    /// Not an evolution.
    Base,
    /// Level (or stats at a level, like Tyrogue).
    Level,
    Happiness,
    Item(Item),
    /// Trade, holding the item if any.
    Trade(Option<Item>),
}

/// How the item is obtained at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Ground,
    Hidden,
    Shop,
    Gift,
}

pub fn evolves_by(dex: u16) -> Evo {
    usize::from(dex)
        .checked_sub(1)
        .and_then(|i| items_data::EVOLVES_BY.get(i))
        .copied()
        .unwrap_or(Evo::Base)
}

/// The evolution steps from `from` up to `to` (each step's species and how
/// it evolves), nearest to `from` first; empty if `to` doesn't come from it.
pub fn steps(from: u16, to: u16) -> Vec<(u16, Evo)> {
    let mut out = Vec::new();
    let mut cur = to;
    while cur != from {
        let prev = EVOLVES_FROM
            .get(usize::from(cur).wrapping_sub(1))
            .copied()
            .unwrap_or(0);
        if prev == 0 {
            return Vec::new();
        }
        out.push((cur, evolves_by(cur)));
        cur = prev;
    }
    out.reverse();
    out
}

/// Where `item` is found in `version`: `(place, how)`.
pub fn places(item: Item, version: Version) -> Vec<(&'static str, How)> {
    let table = match version {
        Version::Red => items_data::RED,
        Version::Blue => items_data::BLUE,
        Version::Yellow => items_data::YELLOW,
        Version::Gold => items_data::GOLD,
        Version::Silver => items_data::SILVER,
        Version::Crystal => items_data::CRYSTAL,
    };
    table
        .iter()
        .filter(|(i, _, _)| *i == item)
        .map(|&(_, m, h)| (m, h))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_and_items() {
        // Oddish → Gloom (level) → Vileplume (Leaf Stone).
        assert_eq!(
            steps(43, 45),
            [(44, Evo::Level), (45, Evo::Item(Item::LeafStone))]
        );
        assert_eq!(evolves_by(212), Evo::Trade(Some(Item::MetalCoat))); // Scizor
        assert_eq!(evolves_by(65), Evo::Trade(None)); // Alakazam
        assert!(steps(1, 6).is_empty());
        // Leaf Stone: Celadon in Red, Bill's grandpa in Gold.
        assert!(places(Item::LeafStone, Version::Red)
            .iter()
            .any(|(m, h)| m.contains("Azulona") && *h == How::Shop));
        assert!(!places(Item::LeafStone, Version::Gold).is_empty());
        for v in [Version::Gold, Version::Silver, Version::Crystal] {
            for i in [
                Item::SunStone,
                Item::KingsRock,
                Item::MetalCoat,
                Item::DragonScale,
                Item::UpGrade,
            ] {
                assert!(!places(i, v).is_empty(), "{i:?} {v:?}");
            }
        }
    }
}
