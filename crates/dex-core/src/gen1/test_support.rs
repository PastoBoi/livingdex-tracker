//! Builds synthetic Gen 1 saves for tests and demos. Never used on real files.

use super::*;

pub struct SaveBuilder {
    bytes: Vec<u8>,
}

impl Default for SaveBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl SaveBuilder {
    /// A valid, empty save: trainer "RED", ID 12345, boxes initialized, box 1 active.
    pub fn new() -> Self {
        let mut bytes = vec![0u8; SAVE_SIZE];
        bytes[PLAYER_NAME..PLAYER_NAME + NAME_LEN]
            .copy_from_slice(&charset::encode("RED", NAME_LEN));
        bytes[TRAINER_ID..TRAINER_ID + 2].copy_from_slice(&12345u16.to_be_bytes());
        bytes[CURRENT_BOX] = 0x80;
        let mut b = Self { bytes };
        b.write_list(PARTY, PARTY_CAPACITY, PARTY_MON_LEN, 0x21, &[]);
        b.write_list(CURRENT_BOX_DATA, BOX_CAPACITY, BOX_MON_LEN, 3, &[]);
        for i in 0..BOX_COUNT {
            b.write_list(box_offset(i), BOX_CAPACITY, BOX_MON_LEN, 3, &[]);
        }
        b
    }

    fn set_bits(&mut self, at: usize, dex: &[u16]) {
        for &d in dex {
            let n = usize::from(d) - 1;
            self.bytes[at + n / 8] |= 1 << (n % 8);
        }
    }

    pub fn owned(mut self, dex: &[u16]) -> Self {
        self.set_bits(DEX_OWNED, dex);
        self
    }

    pub fn seen(mut self, dex: &[u16]) -> Self {
        self.set_bits(DEX_SEEN, dex);
        self
    }

    pub fn badges(mut self, bits: u8) -> Self {
        self.bytes[BADGES] = bits;
        self
    }

    pub fn play_time(mut self, hours: u8, minutes: u8) -> Self {
        self.bytes[PLAY_TIME] = hours;
        self.bytes[PLAY_TIME + 2] = minutes;
        self
    }

    /// `(dex, level)` pairs.
    pub fn party(mut self, mons: &[(u16, u8)]) -> Self {
        let mons = to_index(mons);
        self.write_list(PARTY, PARTY_CAPACITY, PARTY_MON_LEN, 0x21, &mons);
        self
    }

    /// Fill PC box `index` (0-based). The active box goes to the live copy.
    pub fn pc_box(mut self, index: usize, mons: &[(u16, u8)]) -> Self {
        let mons = to_index(mons);
        let off = if index == usize::from(self.bytes[CURRENT_BOX] & 0x7F) {
            CURRENT_BOX_DATA
        } else {
            box_offset(index)
        };
        self.write_list(off, BOX_CAPACITY, BOX_MON_LEN, 3, &mons);
        self
    }

    /// Write box `index` in bank 2/3 even if it is the active box.
    pub fn stale_bank_box(mut self, index: usize, mons: &[(u16, u8)]) -> Self {
        let mons = to_index(mons);
        self.write_list(box_offset(index), BOX_CAPACITY, BOX_MON_LEN, 3, &mons);
        self
    }

    pub fn current_box(mut self, index: u8) -> Self {
        self.bytes[CURRENT_BOX] = (self.bytes[CURRENT_BOX] & 0x80) | index;
        self
    }

    pub fn boxes_initialized(mut self, yes: bool) -> Self {
        self.bytes[CURRENT_BOX] = (self.bytes[CURRENT_BOX] & 0x7F) | if yes { 0x80 } else { 0 };
        self
    }

    pub fn daycare(mut self, dex: u16, level: u8) -> Self {
        self.bytes[DAYCARE_IN_USE] = 1;
        let name = crate::species::name(dex).unwrap_or("?").to_uppercase();
        self.bytes[DAYCARE_NICK..DAYCARE_NICK + NAME_LEN]
            .copy_from_slice(&charset::encode(&name, NAME_LEN));
        self.bytes[DAYCARE_MON] = species::dex_to_index(dex).unwrap();
        self.bytes[DAYCARE_MON + 3] = level;
        self
    }

    /// Put a raw internal species index in party slot 1 (for glitch tests).
    pub fn raw_party_species(&mut self, index: u8) {
        self.write_list(
            PARTY,
            PARTY_CAPACITY,
            PARTY_MON_LEN,
            0x21,
            &[(index, 5, "GLITCH".into())],
        );
    }

    fn write_list(
        &mut self,
        off: usize,
        cap: usize,
        mon_len: usize,
        level_off: usize,
        mons: &[(u8, u8, String)],
    ) {
        let b = &mut self.bytes;
        b[off] = mons.len() as u8;
        let species = off + 1;
        let data = species + cap + 1;
        let ots = data + cap * mon_len;
        let nicks = ots + cap * NAME_LEN;
        for (i, (index, level, nick)) in mons.iter().enumerate() {
            b[species + i] = *index;
            let m = data + i * mon_len;
            b[m] = *index;
            b[m + 3] = *level;
            b[m + level_off] = *level;
            b[ots + i * NAME_LEN..ots + (i + 1) * NAME_LEN]
                .copy_from_slice(&charset::encode("RED", NAME_LEN));
            b[nicks + i * NAME_LEN..nicks + (i + 1) * NAME_LEN]
                .copy_from_slice(&charset::encode(nick, NAME_LEN));
        }
        b[species + mons.len()] = 0xFF;
    }

    /// Finish the save, writing all checksums.
    pub fn build(mut self) -> Vec<u8> {
        let b = &mut self.bytes;
        b[MAIN_CHECKSUM] = checksum(&b[MAIN_RANGE]);
        for bank in [BANK2, BANK3] {
            let end = bank + BANK_CHECKSUM_OFFSET;
            b[end] = checksum(&b[bank..end]);
            for i in 0..BOXES_PER_BANK {
                let o = bank + i * BOX_SIZE;
                b[end + 1 + i] = checksum(&b[o..o + BOX_SIZE]);
            }
        }
        self.bytes
    }
}

fn to_index(mons: &[(u16, u8)]) -> Vec<(u8, u8, String)> {
    mons.iter()
        .map(|&(dex, level)| {
            let name = crate::species::name(dex).unwrap_or("?").to_uppercase();
            (
                species::dex_to_index(dex).expect("valid Gen 1 dex number"),
                level,
                name,
            )
        })
        .collect()
}
