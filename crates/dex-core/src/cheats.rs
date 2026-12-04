//! Quick cheats for the live game: Rare Candies and max money, written to
//! WRAM (they stick once the player saves in-game). Addresses from the pret
//! `.sym` files; the bag is `count, (item, qty)×n, 0xFF` in every game.

use crate::live::Version;

/// Bag slots (Gen 1 bag / Gen 2 items pocket).
pub const BAG_SLOTS: usize = 20;
/// Bytes of the bag: count + 20 pairs + terminator.
pub const BAG_LEN: usize = 1 + BAG_SLOTS * 2 + 1;

pub struct Addrs {
    pub money: u16,
    pub bag: u16,
    pub rare_candy: u8,
    /// Money bytes when maxed: BCD 999999 in Gen 1, big-endian 999999 in Gen 2.
    pub max_money: [u8; 3],
}

pub fn addrs(v: Version) -> Addrs {
    let (money, bag) = match v {
        Version::Red | Version::Blue => (0xD347, 0xD31D),
        Version::Yellow => (0xD346, 0xD31C),
        Version::Gold | Version::Silver => (0xD573, 0xD5B7),
        Version::Crystal => (0xD84E, 0xD892),
    };
    let gen2 = v.is_color();
    Addrs {
        money,
        bag,
        rare_candy: if gen2 { 0x20 } else { 0x28 },
        max_money: if gen2 {
            [0x0F, 0x42, 0x3F]
        } else {
            [0x99, 0x99, 0x99]
        },
    }
}

/// Puts 99 of `item` in `bag` (topping up its stack, else a new slot).
/// False if the bag is full or doesn't look like a bag.
pub fn give_99(bag: &mut [u8], item: u8) -> bool {
    let n = usize::from(bag[0]);
    if n > BAG_SLOTS || bag.len() < BAG_LEN || bag[1 + n * 2] != 0xFF {
        return false;
    }
    if let Some(i) = (0..n).find(|&i| bag[1 + i * 2] == item) {
        bag[2 + i * 2] = 99;
        return true;
    }
    if n == BAG_SLOTS {
        return false;
    }
    bag[1 + n * 2] = item;
    bag[2 + n * 2] = 99;
    bag[3 + n * 2] = 0xFF;
    bag[0] += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rare_candies() {
        let mut bag = [0u8; BAG_LEN];
        bag[..4].copy_from_slice(&[1, 0x04, 5, 0xFF]); // 5 Poké Balls
        assert!(give_99(&mut bag, 0x28));
        assert_eq!(bag[..6], [2, 0x04, 5, 0x28, 99, 0xFF]);
        bag[4] = 3;
        assert!(give_99(&mut bag, 0x28));
        assert_eq!(bag[..6], [2, 0x04, 5, 0x28, 99, 0xFF]);
        // Full bag without candies; garbage (no terminator).
        let mut full = [0x01u8; BAG_LEN];
        full[0] = 20;
        full[BAG_LEN - 1] = 0xFF;
        assert!(!give_99(&mut full, 0x28));
        assert!(!give_99(&mut [0u8; BAG_LEN], 0x28));
        assert_eq!(addrs(Version::Crystal).rare_candy, 0x20);
    }
}
