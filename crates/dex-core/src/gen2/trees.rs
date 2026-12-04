//! Which headbutt trees are rare for a trainer (pret `GetTreeScore`, the same
//! formula as tshadowknight's "Headbutt Grid"): a tree's score is
//! `((x * y + x + y) / 5) % 10` for its map coordinates (the tile the player
//! faces, border included), compared with the trainer ID mod 10.

use super::Game;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKind {
    /// Rare table, 80 % chance of a Pokémon.
    Rare,
    /// Common table, 50 %.
    Good,
    /// Common table, 10 %.
    Bad,
}

pub fn tree_kind(x: u8, y: u8, trainer_id: u16) -> TreeKind {
    let (x, y) = (u16::from(x), u16::from(y));
    let score = (x * y + x + y) / 5 % 10;
    match (score + 10 - trainer_id % 10) % 10 {
        0 => TreeKind::Rare,
        1..=4 => TreeKind::Good,
        _ => TreeKind::Bad,
    }
}

impl Game {
    /// WRAM addresses of `(wPlayerMapX, wPlayerDirection, wBattleMode)`;
    /// wPlayerMapY follows X.
    pub fn player_addrs(self) -> (u16, u16, u16) {
        let l = self.layout();
        (l.player_map_x, l.player_direction, l.battle_mode)
    }
}

/// Map offset of the tile in front of the player for a wPlayerDirection value.
pub fn facing_offset(direction: u8) -> (i8, i8) {
    match direction >> 2 & 3 {
        0 => (0, 1),  // down
        1 => (0, -1), // up
        2 => (-1, 0), // left
        _ => (1, 0),  // right
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_like_the_game() {
        // (4, 4): (16 + 8) / 5 = 4 -> rare for IDs ending in 4.
        assert_eq!(tree_kind(4, 4, 12344), TreeKind::Rare);
        assert_eq!(tree_kind(4, 4, 12343), TreeKind::Good); // score is 1 above
        assert_eq!(tree_kind(4, 4, 12340), TreeKind::Good); // 4 above
        assert_eq!(tree_kind(4, 4, 12349), TreeKind::Bad); // 5 above (wraps)
        assert_eq!(tree_kind(4, 4, 12345), TreeKind::Bad); // below
                                                           // 16-bit products: (200 * 200 + 400) / 5 = 8080 -> 0.
        assert_eq!(tree_kind(200, 200, 40), TreeKind::Rare);
        assert_eq!(facing_offset(12), (1, 0));
    }
}
