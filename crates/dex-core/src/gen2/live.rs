//! Live snapshot of a running Gold / Silver / Crystal game.
//!
//! The save routine copies `wGameData..wGameDataEnd` (WRAM bank 1) straight to
//! `sGameData`; PC boxes, the current one included, live only in SRAM. So the
//! snapshot is SRAM with that one block laid over it.

use super::{charset, Game, BOX_COUNT, NAME_LEN, SAVE_SIZE};
use crate::tracker::TrackedSave;

/// `wram` is the flat view from 0xC000: bank 0, then bank 1 (0xD000..0xE000).
pub const WRAM_START: u16 = 0xC000;
pub const WRAM_SIZE: usize = 0x2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    Morning,
    Day,
    Night,
}

#[derive(Debug, Clone)]
pub struct LiveState {
    /// `(map group, map number)`, as in pret's `map_constants.asm`.
    pub map: (u8, u8),
    pub time: TimeOfDay,
    pub save: TrackedSave,
}

pub fn snapshot(sram: &[u8], wram: &[u8], game: Game) -> Option<LiveState> {
    if sram.len() < SAVE_SIZE || wram.len() < WRAM_SIZE {
        return None;
    }
    let l = game.layout();
    let w = |addr: u16| usize::from(addr - WRAM_START);
    let mut sav = sram[..SAVE_SIZE].to_vec();
    let range = l.data_range();
    let start = w(l.game_data);
    sav[range.clone()].copy_from_slice(&wram[start..start + range.len()]);

    let name = &sav[l.save(l.player_name)..l.save(l.player_name) + NAME_LEN];
    let started = name[0] != charset::TERMINATOR
        && name[0] != 0
        && name.contains(&charset::TERMINATOR)
        && sav[l.save(l.party)] <= 6
        && usize::from(sav[l.save(l.cur_box)] & 0x0F) < BOX_COUNT;
    if !started {
        return None;
    }
    super::fix_checksum(&mut sav, game);
    let save = super::parse(&sav, game).ok()?;
    let g = w(l.map_group);
    Some(LiveState {
        map: (wram[g], wram[g + 1]),
        // MORN_F, DAY_F, NITE_F; DARKNESS_F (dark caves) counts as night.
        time: match wram[w(l.time_of_day)] {
            0 => TimeOfDay::Morning,
            1 => TimeOfDay::Day,
            _ => TimeOfDay::Night,
        },
        save,
    })
}

#[cfg(test)]
mod tests {
    use super::super::test_support::Gen2Builder;
    use super::*;

    #[test]
    fn wram_game_data_wins_over_sram() {
        for game in [Game::GoldSilver, Game::Crystal] {
            let sram = Gen2Builder::new(game).build();
            let newer = Gen2Builder::new(game).caught(&[25]).build();
            let l = game.layout();
            let mut wram = vec![0u8; WRAM_SIZE];
            let start = usize::from(l.game_data - WRAM_START);
            let r = l.data_range();
            wram[start..start + r.len()].copy_from_slice(&newer[r]);
            wram[usize::from(l.map_group - WRAM_START)..][..2].copy_from_slice(&[24, 4]);
            let live = snapshot(&sram, &wram, game).unwrap();
            assert_eq!(live.map, (24, 4));
            assert!(live.save.entries[24].owned);
            // A cleared WRAM (title screen) is not a game yet.
            assert!(snapshot(&sram, &vec![0u8; WRAM_SIZE], game).is_none());
        }
    }
}
