//! Gen 2 (international Gold / Silver / Crystal) save parser. Read-only.
//!
//! The save's game data (`sGameData`) is a byte-for-byte copy of WRAM
//! `wGameData..wGameDataEnd`, so every field is given by its WRAM address
//! (from pret's pokegold / pokecrystal symbol files) and mapped with [`Layout::save`].

pub mod clock;
pub mod encounters;
mod encounters_data;
pub mod live;
pub mod trees;

use crate::gen1::{bit, charset, MonList, NAME_LEN};
use crate::species::NAMES;
use crate::tracker::{DexEntry, HeldMon, Location, PlayTime, TrackedSave, Warning};
use crate::Error;

pub const SAVE_SIZE: usize = 0x8000;
pub const SPECIES: usize = 251;

const GAME_DATA: usize = 0x2009;
const CHECK_VALUE_1: usize = 0x2008;
const CHECK_VALUE: u8 = 0x63;
const CHECK_VALUE_2: u8 = 0x7F;
const EGG: u8 = 0xFD;
pub(crate) const BOX_SIZE: usize = 0x44E;
const BOX_CAPACITY: usize = 20;
pub(crate) const BOX_COUNT: usize = 14;
const PARTY_CAPACITY: usize = 6;
pub(crate) const PARTY_SIZE: usize = 0x1AC;
const DEX_BYTES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Game {
    GoldSilver,
    Crystal,
}

/// WRAM addresses of the fields the tracker reads, plus the save's checksum spots.
pub(crate) struct Layout {
    pub game_data: u16,
    pub game_data_end: u16,
    pub checksum: usize,
    pub current_box_data: usize,
    pub player_id: u16,
    pub player_name: u16,
    pub hours: u16,
    pub badges: u16,
    pub cur_box: u16,
    pub map_group: u16,
    pub party: u16,
    pub dex_caught: u16,
    pub dex_seen: u16,
    pub day_care_man: u16,
    pub breed_mon1_nick: u16,
    pub breed_mon1: u16,
    pub day_care_lady: u16,
    pub breed_mon2_nick: u16,
    pub breed_mon2: u16,
    pub time_of_day: u16,
    /// wPlayerMapX; wPlayerMapY follows.
    pub player_map_x: u16,
    pub player_direction: u16,
    pub battle_mode: u16,
    /// wStartDay; wStartHour, wStartMinute, wStartSecond follow.
    pub start_day: u16,
    pub cur_day: u16,
    /// HRAM: hRTCDayHi; hRTCDayLo, hRTCHours, hRTCMinutes, hRTCSeconds follow.
    pub h_rtc: u16,
    pub h_hours: u16,
    pub h_minutes: u16,
}

const GOLD_SILVER: Layout = Layout {
    game_data: 0xD1A1,
    game_data_end: 0xDF01,
    checksum: 0x2D69,
    current_box_data: 0x2D6C,
    player_id: 0xD1A1,
    player_name: 0xD1A3,
    hours: 0xD1EB,
    badges: 0xD57C,
    cur_box: 0xD8BC,
    map_group: 0xDA00,
    party: 0xDA22,
    dex_caught: 0xDBE4,
    dex_seen: 0xDC04,
    day_care_man: 0xDC40,
    breed_mon1_nick: 0xDC41,
    breed_mon1: 0xDC57,
    day_care_lady: 0xDC77,
    breed_mon2_nick: 0xDC7A,
    breed_mon2: 0xDC90,
    time_of_day: 0xD56F,
    player_map_x: 0xD20D,
    player_direction: 0xD205,
    battle_mode: 0xD116,
    start_day: 0xD1DC,
    cur_day: 0xD1F2,
    h_rtc: 0xFF8F,
    h_hours: 0xFF96,
    h_minutes: 0xFF98,
};

const CRYSTAL: Layout = Layout {
    game_data: 0xD47B,
    game_data_end: 0xDFF5,
    checksum: 0x2D0D,
    current_box_data: 0x2D10,
    player_id: 0xD47B,
    player_name: 0xD47D,
    hours: 0xD4C4,
    badges: 0xD857,
    cur_box: 0xDB72,
    map_group: 0xDCB5,
    party: 0xDCD7,
    dex_caught: 0xDE99,
    dex_seen: 0xDEB9,
    day_care_man: 0xDEF5,
    breed_mon1_nick: 0xDEF6,
    breed_mon1: 0xDF0C,
    day_care_lady: 0xDF2C,
    breed_mon2_nick: 0xDF2F,
    breed_mon2: 0xDF45,
    time_of_day: 0xD848,
    player_map_x: 0xD4E6,
    player_direction: 0xD4DE,
    battle_mode: 0xD22D,
    start_day: 0xD4B6,
    cur_day: 0xD4CB,
    h_rtc: 0xFF8D,
    h_hours: 0xFF94,
    h_minutes: 0xFF96,
};

impl Layout {
    /// Save-file offset of WRAM address `w` inside the game data.
    pub fn save(&self, w: u16) -> usize {
        GAME_DATA + usize::from(w - self.game_data)
    }

    pub fn data_range(&self) -> std::ops::Range<usize> {
        GAME_DATA..self.save(self.game_data_end)
    }
}

impl Game {
    pub(crate) fn layout(self) -> &'static Layout {
        match self {
            Game::GoldSilver => &GOLD_SILVER,
            Game::Crystal => &CRYSTAL,
        }
    }

    /// The save's check bytes (0x63 before the data, 0x7F after the checksum).
    pub fn detect(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < SAVE_SIZE || bytes[CHECK_VALUE_1] != CHECK_VALUE {
            return None;
        }
        [Game::GoldSilver, Game::Crystal]
            .into_iter()
            .find(|g| bytes[g.layout().checksum + 2] == CHECK_VALUE_2)
    }
}

/// Gen 2 checksum: 16-bit wrapping byte sum, stored little-endian.
pub fn checksum(bytes: &[u8]) -> u16 {
    bytes
        .iter()
        .fold(0u16, |acc, &b| acc.wrapping_add(u16::from(b)))
}

/// Recompute the stored game-data checksum after editing `sav`.
pub fn fix_checksum(sav: &mut [u8], game: Game) {
    let l = game.layout();
    let sum = checksum(&sav[l.data_range()]);
    sav[l.checksum..l.checksum + 2].copy_from_slice(&sum.to_le_bytes());
}

/// File offset of PC box `index` (0-based): boxes 1–7 in bank 2, 8–14 in bank 3.
pub(crate) fn box_offset(index: usize) -> usize {
    let (bank, i) = if index < 7 {
        (0x4000, index)
    } else {
        (0x6000, index - 7)
    };
    bank + i * (BOX_SIZE + 2)
}

fn list(data: &[u8], capacity: usize, mon_len: usize) -> MonList<'_> {
    MonList {
        data,
        capacity,
        mon_len,
        level_offset: 0x1F,
    }
}

const UNOWN: u8 = 201;

/// Unown's letter from the DVs at 0x15 of its struct (pret `GetUnownLetter`):
/// the middle two bits of each DV, in order atk/def/spd/spc, divided by 10.
fn unown_letter(species: u8, mon: &[u8]) -> Option<char> {
    if species != UNOWN {
        return None;
    }
    let (a, b) = (mon[0x15], mon[0x16]);
    let v = ((a & 0x60) << 1) | ((a & 0x06) << 3) | ((b & 0x60) >> 3) | ((b & 0x06) >> 1);
    Some(char::from(b'A' + v / 10))
}

/// Shiny from the DVs at 0x15 (pret `CheckShininess`): Defense, Speed and
/// Special 10, Attack 2, 3, 6, 7, 10, 11, 14 or 15.
fn is_shiny(mon: &[u8]) -> bool {
    let (a, b) = (mon[0x15], mon[0x16]);
    a & 0x0F == 10 && b == 0xAA && a & 0x20 != 0
}

pub fn parse(bytes: &[u8], game: Game) -> Result<TrackedSave, Error> {
    if bytes.len() < SAVE_SIZE {
        return Err(Error::TooSmall { len: bytes.len() });
    }
    let sav = &bytes[..SAVE_SIZE];
    let l = game.layout();
    let at = |w: u16| l.save(w);

    let stored = u16::from_le_bytes([sav[l.checksum], sav[l.checksum + 1]]);
    let computed = checksum(&sav[l.data_range()]);
    if stored != computed {
        return Err(Error::BadChecksum { stored, computed });
    }

    let mut warnings = Vec::new();
    let mut held: Vec<(u8, HeldMon)> = Vec::new();
    let mut push = |list: MonList, location: Location, warnings: &mut Vec<Warning>| match list
        .entries()
    {
        Some(entries) => held.extend(entries.into_iter().map(|(species, nickname, level, mon)| {
            (
                species,
                HeldMon {
                    location,
                    nickname,
                    level,
                    form: unown_letter(species, mon),
                    shiny: is_shiny(mon),
                },
            )
        })),
        None => warnings.push(Warning::InvalidCount(location)),
    };

    let party = at(l.party);
    push(
        list(&sav[party..party + PARTY_SIZE], PARTY_CAPACITY, 48),
        Location::Party,
        &mut warnings,
    );

    let current_box = usize::from(sav[at(l.cur_box)] & 0x0F);
    if current_box >= BOX_COUNT {
        warnings.push(Warning::CurrentBoxOutOfRange(current_box as u8));
    }
    for b in 0..BOX_COUNT {
        // The active box lives at sBox; its bank copy may be stale.
        let off = if b == current_box {
            l.current_box_data
        } else {
            box_offset(b)
        };
        push(
            list(&sav[off..off + BOX_SIZE], BOX_CAPACITY, 32),
            Location::Box(b as u8 + 1),
            &mut warnings,
        );
    }

    for (flag, nick, mon) in [
        (l.day_care_man, l.breed_mon1_nick, l.breed_mon1),
        (l.day_care_lady, l.breed_mon2_nick, l.breed_mon2),
    ] {
        if sav[at(flag)] & 1 != 0 {
            let (nick, mon) = (at(nick), at(mon));
            held.push((
                sav[mon],
                HeldMon {
                    location: Location::DayCare,
                    nickname: charset::decode(&sav[nick..nick + NAME_LEN]),
                    level: sav[mon + 0x1F],
                    form: unown_letter(sav[mon], &sav[mon..mon + 0x20]),
                    shiny: is_shiny(&sav[mon..mon + 0x20]),
                },
            ));
        }
    }

    let caught = &sav[at(l.dex_caught)..at(l.dex_caught) + DEX_BYTES];
    let seen = &sav[at(l.dex_seen)..at(l.dex_seen) + DEX_BYTES];
    let mut entries: Vec<DexEntry> = NAMES
        .iter()
        .enumerate()
        .map(|(i, &name)| DexEntry {
            dex: i as u16 + 1,
            name,
            seen: bit(seen, i),
            owned: bit(caught, i),
            held: Vec::new(),
            pending_from: None,
        })
        .collect();

    let mut glitch = 0;
    for (species, mon) in held {
        match usize::from(species) {
            s @ 1..=SPECIES => entries[s - 1].held.push(mon),
            _ if species == EGG => {}
            _ => glitch += 1,
        }
    }
    if glitch > 0 {
        warnings.push(Warning::GlitchIgnored(glitch));
    }

    let name = at(l.player_name);
    let id = at(l.player_id);
    let t = at(l.hours);
    let badges = at(l.badges);
    crate::tracker::mark_pending(&mut entries);
    Ok(TrackedSave {
        generation: 2,
        game: match game {
            Game::GoldSilver => "Gold / Silver",
            Game::Crystal => "Crystal",
        },
        trainer: charset::decode(&sav[name..name + NAME_LEN]),
        trainer_id: u16::from_be_bytes([sav[id], sav[id + 1]]),
        badges: (sav[badges].count_ones() + sav[badges + 1].count_ones()) as u8,
        play_time: PlayTime {
            hours: u16::from_be_bytes([sav[t], sav[t + 1]]),
            minutes: sav[t + 2],
            seconds: sav[t + 3],
        },
        entries,
        warnings,
    })
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    /// A valid, empty Gen 2 save of `game`: trainer "GOLD", ID 12345, box 1 active.
    pub struct Gen2Builder {
        pub bytes: Vec<u8>,
        game: Game,
    }

    impl Gen2Builder {
        pub fn new(game: Game) -> Self {
            let l = game.layout();
            let mut bytes = vec![0u8; SAVE_SIZE];
            bytes[CHECK_VALUE_1] = CHECK_VALUE;
            bytes[l.checksum + 2] = CHECK_VALUE_2;
            let name = l.save(l.player_name);
            bytes[name..name + NAME_LEN].copy_from_slice(&charset::encode("GOLD", NAME_LEN));
            let id = l.save(l.player_id);
            bytes[id..id + 2].copy_from_slice(&12345u16.to_be_bytes());
            bytes[l.save(l.party) + 1] = 0xFF;
            for off in (0..BOX_COUNT).map(box_offset).chain([l.current_box_data]) {
                bytes[off + 1] = 0xFF;
            }
            Self { bytes, game }
        }

        fn layout(&self) -> &'static Layout {
            self.game.layout()
        }

        pub fn caught(mut self, dex: &[u16]) -> Self {
            let at = self.layout().save(self.layout().dex_caught);
            for &d in dex {
                let n = usize::from(d) - 1;
                self.bytes[at + n / 8] |= 1 << (n % 8);
            }
            self
        }

        /// Puts `(species, level)` in the party.
        pub fn party(mut self, mons: &[(u8, u8)]) -> Self {
            let at = self.layout().save(self.layout().party);
            self.bytes[at] = mons.len() as u8;
            for (i, &(species, level)) in mons.iter().enumerate() {
                self.bytes[at + 1 + i] = species;
                self.bytes[at + 8 + i * 48 + 0x1F] = level;
            }
            self.bytes[at + 1 + mons.len()] = 0xFF;
            self
        }

        /// Puts `species` in PC box `index` (0-based) bank copy.
        pub fn in_box(mut self, index: usize, species: u8) -> Self {
            let at = box_offset(index);
            self.bytes[at] = 1;
            self.bytes[at + 1] = species;
            self.bytes[at + 2] = 0xFF;
            self
        }

        pub fn build(mut self) -> Vec<u8> {
            let l = self.layout();
            let sum = checksum(&self.bytes[l.data_range()]);
            self.bytes[l.checksum..l.checksum + 2].copy_from_slice(&sum.to_le_bytes());
            self.bytes
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::Gen2Builder;
    use super::*;
    use crate::Status;

    #[test]
    fn unown_letters_from_dvs() {
        let mon = |a: u8, b: u8| {
            let mut m = [0u8; 0x20];
            (m[0x15], m[0x16]) = (a, b);
            m
        };
        assert_eq!(unown_letter(UNOWN, &mon(0, 0)), Some('A'));
        assert_eq!(unown_letter(UNOWN, &mon(0x20, 0)), Some('G')); // 64 / 10
        assert_eq!(unown_letter(UNOWN, &mon(0xFF, 0xFF)), Some('Z')); // 255 / 10
        assert_eq!(unown_letter(25, &mon(0, 0)), None);
        assert!(is_shiny(&mon(0xEA, 0xAA)));
        assert!(!is_shiny(&mon(0xDA, 0xAA))); // Attack 13
        assert!(!is_shiny(&mon(0xEA, 0xAB)));
    }

    #[test]
    fn detects_and_parses_both_layouts() {
        for game in [Game::GoldSilver, Game::Crystal] {
            let bytes = Gen2Builder::new(game)
                .caught(&[152, 251])
                .party(&[(155, 5), (EGG, 1)])
                .in_box(8, 249)
                .build();
            let save = crate::parse(&bytes).unwrap();
            assert_eq!(save.generation, 2);
            assert_eq!(save.trainer, "GOLD");
            assert_eq!(save.trainer_id, 12345);
            assert_eq!(save.entries.len(), 251);
            let e = |d: usize| &save.entries[d - 1];
            assert_eq!(e(152).status(), Status::Registered);
            assert_eq!(e(155).status(), Status::Held);
            assert_eq!(e(155).held[0].level, 5);
            assert_eq!(e(249).held[0].location, Location::Box(9));
            assert_eq!(e(251).name, "Celebi");
            assert!(save.warnings.is_empty(), "{:?}", save.warnings);
        }
    }

    #[test]
    fn bad_checksum_is_an_error() {
        let mut bytes = Gen2Builder::new(Game::Crystal).build();
        bytes[GAME_DATA] ^= 1;
        assert!(matches!(
            parse(&bytes, Game::Crystal),
            Err(Error::BadChecksum { .. })
        ));
    }

    #[test]
    fn gen1_saves_are_not_detected_as_gen2() {
        let bytes = crate::gen1::test_support::SaveBuilder::new().build();
        assert_eq!(Game::detect(&bytes), None);
        assert_eq!(crate::parse(&bytes).unwrap().generation, 1);
    }
}
