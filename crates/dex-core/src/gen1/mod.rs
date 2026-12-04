//! Gen 1 (international Red / Blue / Yellow) save parser. Read-only.
//!
//! See CLAUDE.md for the offset table and the gotchas this code handles.

pub mod charset;
pub mod encounters;
mod encounters_data;
mod encounters_yellow;
pub mod live;
mod specials_data;
pub mod species;
#[doc(hidden)]
pub mod test_support;

use crate::species::NAMES;
use crate::tracker::{DexEntry, HeldMon, Location, PlayTime, TrackedSave, Warning};
use crate::Error;

pub const SAVE_SIZE: usize = 0x8000;

pub(crate) const PLAYER_NAME: usize = 0x2598;
pub(crate) const DEX_OWNED: usize = 0x25A3;
pub(crate) const DEX_SEEN: usize = 0x25B6;
pub(crate) const DEX_BYTES: usize = 19;
pub(crate) const BADGES: usize = 0x2602;
pub(crate) const TRAINER_ID: usize = 0x2605;
pub(crate) const CURRENT_BOX: usize = 0x284C;
pub(crate) const PLAY_TIME: usize = 0x2CED;
pub(crate) const DAYCARE_IN_USE: usize = 0x2CF4;
pub(crate) const DAYCARE_NICK: usize = 0x2CF5;
pub(crate) const DAYCARE_MON: usize = 0x2D0B;
pub(crate) const PARTY: usize = 0x2F2C;
pub(crate) const CURRENT_BOX_DATA: usize = 0x30C0;
pub(crate) const MAIN_CHECKSUM: usize = 0x3523;
pub(crate) const MAIN_RANGE: std::ops::Range<usize> = PLAYER_NAME..MAIN_CHECKSUM;

pub(crate) const BANK2: usize = 0x4000;
pub(crate) const BANK3: usize = 0x6000;
pub(crate) const BANK_CHECKSUM_OFFSET: usize = 0x1A4C;
pub(crate) const BOX_SIZE: usize = 0x462;
pub(crate) const BOX_CAPACITY: usize = 20;
pub(crate) const BOXES_PER_BANK: usize = 6;
pub(crate) const BOX_COUNT: usize = 12;
pub(crate) const PARTY_CAPACITY: usize = 6;

pub(crate) const NAME_LEN: usize = 11;
const BOX_MON_LEN: usize = 33;
const PARTY_MON_LEN: usize = 44;

/// Gen 1 checksum: bitwise NOT of the wrapping byte sum.
pub fn checksum(bytes: &[u8]) -> u8 {
    !bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// File offset of PC box `index` (0-based) in bank 2/3.
pub(crate) fn box_offset(index: usize) -> usize {
    let bank = if index < BOXES_PER_BANK { BANK2 } else { BANK3 };
    bank + (index % BOXES_PER_BANK) * BOX_SIZE
}

/// A stored Pokémon list (party or box): `count, species[cap]+0xFF, mons, OTs, nicknames`.
/// `(species, nickname, level, mon struct)` of one list slot.
pub(crate) type MonSlot<'a> = (u8, String, u8, &'a [u8]);

pub(crate) struct MonList<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) capacity: usize,
    pub(crate) mon_len: usize,
    pub(crate) level_offset: usize,
}

impl<'a> MonList<'a> {
    fn party(data: &'a [u8]) -> Self {
        // Party structs store the real level at 0x21 (byte 3 is the "box level").
        Self {
            data,
            capacity: PARTY_CAPACITY,
            mon_len: PARTY_MON_LEN,
            level_offset: 0x21,
        }
    }

    fn pc_box(data: &'a [u8]) -> Self {
        Self {
            data,
            capacity: BOX_CAPACITY,
            mon_len: BOX_MON_LEN,
            level_offset: 3,
        }
    }

    /// Returns `(internal species index, nickname, level, mon struct)` for each
    /// slot, or `None` if the count byte is out of range (uninitialized/corrupt data).
    pub(crate) fn entries(&self) -> Option<Vec<MonSlot<'a>>> {
        let count = usize::from(self.data[0]);
        if count > self.capacity {
            return None;
        }
        let species = 1;
        let mons = species + self.capacity + 1;
        let ots = mons + self.capacity * self.mon_len;
        let nicks = ots + self.capacity * NAME_LEN;
        Some(
            (0..count)
                .map(|i| {
                    let mon = mons + i * self.mon_len;
                    let nick = nicks + i * NAME_LEN;
                    (
                        self.data[species + i],
                        charset::decode(&self.data[nick..nick + NAME_LEN]),
                        self.data[mon + self.level_offset],
                        &self.data[mon..mon + self.mon_len],
                    )
                })
                .collect(),
        )
    }
}

pub(crate) fn bit(field: &[u8], n: usize) -> bool {
    field[n / 8] & (1 << (n % 8)) != 0
}

pub fn parse(bytes: &[u8]) -> Result<TrackedSave, Error> {
    if bytes.len() < SAVE_SIZE {
        return Err(Error::TooSmall { len: bytes.len() });
    }
    let sav = &bytes[..SAVE_SIZE];

    let stored = sav[MAIN_CHECKSUM];
    let computed = checksum(&sav[MAIN_RANGE]);
    if stored != computed {
        return Err(Error::BadChecksum {
            stored: stored.into(),
            computed: computed.into(),
        });
    }

    let mut warnings = Vec::new();
    let mut held: Vec<(u8, HeldMon)> = Vec::new();
    let mut push_list =
        |list: MonList, location: Location, warnings: &mut Vec<Warning>| match list.entries() {
            Some(entries) => {
                for (index, nickname, level, _) in entries {
                    held.push((
                        index,
                        HeldMon {
                            location,
                            nickname,
                            level,
                            form: None,
                            shiny: false,
                        },
                    ));
                }
            }
            None => warnings.push(Warning::InvalidCount(location)),
        };

    push_list(
        MonList::party(&sav[PARTY..PARTY + 0x194]),
        Location::Party,
        &mut warnings,
    );

    let box_byte = sav[CURRENT_BOX];
    let current_box = usize::from(box_byte & 0x7F);
    let boxes_initialized = box_byte & 0x80 != 0;
    if current_box >= BOX_COUNT {
        warnings.push(Warning::CurrentBoxOutOfRange(current_box as u8));
    }

    for b in 0..BOX_COUNT {
        let location = Location::Box(b as u8 + 1);
        if b == current_box {
            let data = &sav[CURRENT_BOX_DATA..CURRENT_BOX_DATA + BOX_SIZE];
            push_list(MonList::pc_box(data), location, &mut warnings);
        } else if boxes_initialized {
            let off = box_offset(b);
            push_list(
                MonList::pc_box(&sav[off..off + BOX_SIZE]),
                location,
                &mut warnings,
            );
        }
    }

    if boxes_initialized {
        for (bank, first_box, last_box) in [(BANK2, 1, 6), (BANK3, 7, 12)] {
            let end = bank + BANK_CHECKSUM_OFFSET;
            if checksum(&sav[bank..end]) != sav[end] {
                warnings.push(Warning::BankChecksum {
                    first_box,
                    last_box,
                });
            }
        }
    }

    if sav[DAYCARE_IN_USE] != 0 {
        held.push((
            sav[DAYCARE_MON],
            HeldMon {
                location: Location::DayCare,
                nickname: charset::decode(&sav[DAYCARE_NICK..DAYCARE_NICK + NAME_LEN]),
                level: sav[DAYCARE_MON + 3],
                form: None,
                shiny: false,
            },
        ));
    }

    let owned = &sav[DEX_OWNED..DEX_OWNED + DEX_BYTES];
    let seen = &sav[DEX_SEEN..DEX_SEEN + DEX_BYTES];
    let mut entries: Vec<DexEntry> = NAMES[..151]
        .iter()
        .enumerate()
        .map(|(i, &name)| DexEntry {
            dex: i as u16 + 1,
            name,
            seen: bit(seen, i),
            owned: bit(owned, i),
            held: Vec::new(),
            pending_from: None,
        })
        .collect();

    let mut glitch = 0;
    for (index, mon) in held {
        match species::index_to_dex(index) {
            Some(dex) => entries[usize::from(dex) - 1].held.push(mon),
            None => glitch += 1,
        }
    }
    if glitch > 0 {
        warnings.push(Warning::GlitchIgnored(glitch));
    }

    let pt = &sav[PLAY_TIME..];
    crate::tracker::mark_pending(&mut entries);
    Ok(TrackedSave {
        generation: 1,
        game: "Red / Blue / Yellow",
        trainer: charset::decode(&sav[PLAYER_NAME..PLAYER_NAME + NAME_LEN]),
        trainer_id: u16::from_be_bytes([sav[TRAINER_ID], sav[TRAINER_ID + 1]]),
        badges: sav[BADGES].count_ones() as u8,
        play_time: PlayTime {
            hours: pt[0].into(),
            minutes: pt[2],
            seconds: pt[3],
        },
        entries,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::test_support::SaveBuilder;
    use super::*;
    use crate::tracker::Status;

    #[test]
    fn rejects_small_files() {
        assert!(matches!(
            parse(&[0; 100]),
            Err(Error::TooSmall { len: 100 })
        ));
    }

    #[test]
    fn rejects_bad_checksum() {
        let mut bytes = SaveBuilder::new().build();
        bytes[PLAYER_NAME] ^= 0xFF;
        assert!(matches!(parse(&bytes), Err(Error::BadChecksum { .. })));
    }

    #[test]
    fn accepts_larger_files() {
        let mut bytes = SaveBuilder::new().build();
        bytes.extend_from_slice(&[0; 48]); // e.g. emulator footer
        assert!(parse(&bytes).is_ok());
    }

    #[test]
    fn empty_save_has_151_missing() {
        let save = parse(&SaveBuilder::new().build()).unwrap();
        assert_eq!(save.entries.len(), 151);
        let s = save.summary();
        assert_eq!((s.held, s.registered, s.missing), (0, 0, 151));
        assert_eq!(save.trainer, "RED");
        assert_eq!(save.trainer_id, 12345);
        assert!(save.warnings.is_empty(), "{:?}", save.warnings);
    }

    #[test]
    fn statuses_and_locations() {
        let bytes = SaveBuilder::new()
            .owned(&[1, 4, 7, 25, 150])
            .seen(&[1, 4, 7, 25, 150, 151])
            .party(&[(25, 12)]) // Pikachu
            .pc_box(0, &[(1, 5), (1, 7)]) // two Bulbasaur in the current box
            .pc_box(5, &[(150, 70)]) // Mewtwo, box 6 (bank 2)
            .pc_box(11, &[(7, 9)]) // Squirtle, box 12 (bank 3)
            .daycare(4, 15) // Charmander
            .build();
        let save = parse(&bytes).unwrap();
        let e = |dex: usize| &save.entries[dex - 1];

        assert_eq!(e(25).status(), Status::Held);
        assert_eq!(e(25).held[0].location, Location::Party);
        assert_eq!(e(25).held[0].level, 12);
        assert_eq!(e(1).held.len(), 2);
        assert_eq!(e(1).held[1].level, 7);
        assert_eq!(e(150).held[0].location, Location::Box(6));
        assert_eq!(e(7).held[0].location, Location::Box(12));
        assert_eq!(e(4).held[0].location, Location::DayCare);
        assert_eq!(e(151).status(), Status::Missing);
        assert!(e(151).seen);

        let s = save.summary();
        assert_eq!((s.held, s.registered, s.missing), (5, 0, 146));
        assert_eq!((s.owned, s.seen), (5, 6));
    }

    #[test]
    fn registered_but_not_held() {
        let save = parse(&SaveBuilder::new().owned(&[133]).seen(&[133]).build()).unwrap();
        assert_eq!(save.entries[132].status(), Status::Registered);
    }

    #[test]
    fn current_box_uses_live_copy_not_bank() {
        // Current box is 3 (index 2). Its bank copy holds a stale Bulbasaur; the
        // live copy at 0x30C0 holds a Squirtle.
        let bytes = SaveBuilder::new()
            .current_box(2)
            .pc_box(2, &[(7, 5)])
            .stale_bank_box(2, &[(1, 5)])
            .build();
        let save = parse(&bytes).unwrap();
        assert_eq!(save.entries[6].held[0].location, Location::Box(3));
        assert!(save.entries[0].held.is_empty());
    }

    #[test]
    fn uninitialized_boxes_are_ignored() {
        let mut bytes = SaveBuilder::new().boxes_initialized(false).build();
        // Garbage in bank 2 must not be read.
        bytes[box_offset(1)] = 0xFF;
        let save = parse(&bytes).unwrap();
        assert!(save.warnings.is_empty(), "{:?}", save.warnings);
        assert_eq!(save.summary().held, 0);
    }

    #[test]
    fn bad_bank_checksum_is_a_warning() {
        let mut bytes = SaveBuilder::new().pc_box(7, &[(1, 5)]).build();
        bytes[BANK3 + BANK_CHECKSUM_OFFSET] ^= 0xFF;
        let save = parse(&bytes).unwrap();
        assert_eq!(save.warnings.len(), 1);
        assert_eq!(save.entries[0].status(), Status::Held);
    }

    #[test]
    fn missingno_is_ignored_with_warning() {
        let mut b = SaveBuilder::new();
        b.raw_party_species(0x1F);
        let save = parse(&b.build()).unwrap();
        assert_eq!(save.summary().held, 0);
        assert_eq!(save.warnings.len(), 1);
    }
}
