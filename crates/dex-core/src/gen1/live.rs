//! Live snapshot of a running Red / Blue / Yellow game, from the emulator's memory.
//!
//! The game's save routine copies a few WRAM blocks into SRAM. Laying those
//! blocks over the current SRAM gives exactly the save the game would write if
//! the player saved now; the normal parser then does the rest. See CLAUDE.md.

use super::encounters::Version;
use super::{
    charset, CURRENT_BOX, CURRENT_BOX_DATA, MAIN_CHECKSUM, MAIN_RANGE, PARTY, PLAYER_NAME,
    SAVE_SIZE,
};
use crate::tracker::TrackedSave;

/// Start of work RAM in the Game Boy address space.
pub const WRAM_START: u16 = 0xC000;
/// DMG work RAM size (0xC000..0xE000).
pub const WRAM_SIZE: usize = 0x2000;

/// Red / Blue addresses; Yellow's are all one byte lower (pret pokeyellow.sym).
const W_PLAYER_NAME: u16 = 0xD158;
const W_PARTY: u16 = 0xD163;
const W_MAIN_DATA: u16 = 0xD2F7;
const W_BOX_DATA: u16 = 0xDA80;
const W_CUR_MAP: u16 = 0xD35E;

const MAIN_DATA_SAVE: usize = 0x25A3;
/// wRivalName (0xD34A) inside the main data block.
const RIVAL_NAME_SAVE: usize = 0x25F6;
const MAIN_DATA_LEN: usize = 0x789;

/// `(WRAM address, save offset, length)` of every block the game saves.
const BLOCKS: [(u16, usize, usize); 4] = [
    (W_PLAYER_NAME, PLAYER_NAME, 11),
    (W_PARTY, PARTY, 0x194),
    (W_MAIN_DATA, MAIN_DATA_SAVE, MAIN_DATA_LEN),
    (W_BOX_DATA, CURRENT_BOX_DATA, super::BOX_SIZE),
];

/// What the running game looks like right now.
#[derive(Debug, Clone)]
pub struct LiveState {
    /// Current map id (order of pret's `map_constants.asm`).
    pub map: u8,
    pub save: TrackedSave,
}

fn w(wram: &[u8], addr: u16, version: Version) -> usize {
    let shift = u16::from(version == Version::Yellow);
    usize::from(addr - shift - WRAM_START).min(wram.len())
}

/// Build a snapshot from the cartridge SRAM (32 KiB) and work RAM (0xC000..0xE000).
///
/// Returns `None` while no game is loaded (title screen, intro, a non-Gen 1
/// cartridge…) or if the memory doesn't look like a game in progress.
pub fn snapshot(sram: &[u8], wram: &[u8], version: Version) -> Option<LiveState> {
    if sram.len() < SAVE_SIZE || wram.len() < WRAM_SIZE {
        return None;
    }
    let mut sav = sram[..SAVE_SIZE].to_vec();
    for (addr, off, len) in BLOCKS {
        let start = w(wram, addr, version);
        sav[off..off + len].copy_from_slice(&wram[start..start + len]);
    }

    if !looks_in_progress(&sav) {
        return None;
    }
    sav[MAIN_CHECKSUM] = super::checksum(&sav[MAIN_RANGE]);
    let save = super::parse(&sav).ok()?;
    Some(LiveState {
        map: wram[w(wram, W_CUR_MAP, version)],
        save,
    })
}

/// A started game has a player name, a sane party count and a sane box index.
/// Before a save is loaded (title screen, intro) the game keeps placeholder
/// names, player "NINTEN" and rival "SONY": that is not a game yet.
fn looks_in_progress(sav: &[u8]) -> bool {
    let player = charset::decode(&sav[PLAYER_NAME..PLAYER_NAME + 11]);
    let rival = charset::decode(&sav[RIVAL_NAME_SAVE..RIVAL_NAME_SAVE + 11]);
    if player == "NINTEN" && rival == "SONY" {
        return false;
    }
    let name = &sav[PLAYER_NAME..PLAYER_NAME + 11];
    let name_ok = name.contains(&charset::TERMINATOR)
        && name[0] != charset::TERMINATOR
        && !charset::decode(name).is_empty();
    let party_ok = sav[PARTY] <= super::PARTY_CAPACITY as u8;
    let box_ok = usize::from(sav[CURRENT_BOX] & 0x7F) < super::BOX_COUNT;
    name_ok && party_ok && box_ok
}

#[cfg(test)]
mod tests {
    use super::super::test_support::SaveBuilder;
    use super::*;
    use crate::tracker::{Location, Status};

    /// What the emulator would hold right after loading `save` from SRAM.
    fn memory_from_save(save: &[u8]) -> (Vec<u8>, Vec<u8>) {
        memory_for(save, Version::Red)
    }

    fn memory_for(save: &[u8], version: Version) -> (Vec<u8>, Vec<u8>) {
        let mut wram = vec![0u8; WRAM_SIZE];
        for (addr, off, len) in BLOCKS {
            let s = w(&wram, addr, version);
            wram[s..s + len].copy_from_slice(&save[off..off + len]);
        }
        (save.to_vec(), wram)
    }

    #[test]
    fn snapshot_matches_parsed_save() {
        let save = SaveBuilder::new()
            .owned(&[1, 25])
            .seen(&[1, 25, 151])
            .party(&[(25, 12)])
            .pc_box(0, &[(1, 5)])
            .pc_box(7, &[(7, 9)])
            .build();
        let (sram, wram) = memory_from_save(&save);
        let live = snapshot(&sram, &wram, Version::Red).unwrap();
        let file = crate::parse(&save).unwrap();
        assert_eq!(live.save.entries, file.entries);
        assert_eq!(live.save.trainer, "RED");
    }

    #[test]
    fn live_changes_win_over_stale_sram() {
        // SRAM still has the old save; WRAM has a freshly caught Pikachu in the
        // party and the owned flag set.
        let old = SaveBuilder::new().build();
        let new = SaveBuilder::new()
            .owned(&[25])
            .seen(&[25])
            .party(&[(25, 3)])
            .build();
        let (_, wram) = memory_from_save(&new);
        let live = snapshot(&old, &wram, Version::Red).unwrap();
        let pika = &live.save.entries[24];
        assert_eq!(pika.status(), Status::Held);
        assert_eq!(pika.held[0].location, Location::Party);
        assert!(pika.owned);
    }

    #[test]
    fn current_map_is_read() {
        let save = SaveBuilder::new().build();
        let (sram, mut wram) = memory_from_save(&save);
        wram[usize::from(W_CUR_MAP - WRAM_START)] = 0x21; // Route 22
        assert_eq!(snapshot(&sram, &wram, Version::Red).unwrap().map, 0x21);
        // CurMap lives inside the main data block, at save offset 0x260A.
        assert_eq!(
            MAIN_DATA_SAVE + usize::from(W_CUR_MAP - W_MAIN_DATA),
            0x260A
        );
    }

    #[test]
    fn blocks_line_up_with_save_layout() {
        // The main data block ends exactly where the current box data starts in
        // WRAM, and covers the save offsets the parser reads.
        assert_eq!(
            usize::from(W_MAIN_DATA) + MAIN_DATA_LEN,
            usize::from(W_BOX_DATA)
        );
        assert_eq!(usize::from(W_PARTY) + 0x194, usize::from(W_MAIN_DATA));
        for off in [
            super::super::DEX_OWNED,
            super::super::BADGES,
            CURRENT_BOX,
            super::super::PLAY_TIME,
            super::super::DAYCARE_IN_USE,
        ] {
            assert!(
                (MAIN_DATA_SAVE..MAIN_DATA_SAVE + MAIN_DATA_LEN).contains(&off),
                "{off:#x}"
            );
        }
    }

    #[test]
    fn title_screen_placeholders_are_not_a_game() {
        let save = SaveBuilder::new().build();
        let (sram, mut wram) = memory_from_save(&save);
        let put = |wram: &mut Vec<u8>, addr: u16, s: &str| {
            let at = usize::from(addr - WRAM_START);
            wram[at..at + 11].copy_from_slice(&charset::encode(s, 11));
        };
        put(&mut wram, W_PLAYER_NAME, "NINTEN");
        put(&mut wram, 0xD34A, "SONY");
        assert!(snapshot(&sram, &wram, Version::Red).is_none());
        // A player really called NINTEN, with another rival name, still counts.
        put(&mut wram, 0xD34A, "GARY");
        assert!(snapshot(&sram, &wram, Version::Red).is_some());
        assert_eq!(
            MAIN_DATA_SAVE + usize::from(0xD34A - W_MAIN_DATA),
            RIVAL_NAME_SAVE
        );
    }

    #[test]
    fn no_game_loaded() {
        let sram = vec![0xFFu8; SAVE_SIZE];
        assert!(snapshot(&sram, &vec![0u8; WRAM_SIZE], Version::Red).is_none());
        assert!(snapshot(&sram, &vec![0xFFu8; WRAM_SIZE], Version::Red).is_none());
        assert!(snapshot(&sram[..100], &vec![0u8; WRAM_SIZE], Version::Red).is_none());
    }

    #[test]
    fn yellow_reads_one_byte_lower() {
        let save = SaveBuilder::new().owned(&[25]).party(&[(25, 5)]).build();
        let (sram, wram) = memory_for(&save, Version::Yellow);
        let live = snapshot(&sram, &wram, Version::Yellow).unwrap();
        assert_eq!(live.save.entries, crate::parse(&save).unwrap().entries);
        // Read with Red / Blue addresses, the same memory is not a game.
        let red = snapshot(&sram, &wram, Version::Red);
        assert!(red.is_none_or(|l| l.save.entries != live.save.entries));
    }
}
