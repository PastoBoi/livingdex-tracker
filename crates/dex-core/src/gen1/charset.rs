//! Gen 1 (international) text encoding.

pub const TERMINATOR: u8 = 0x50;

fn decode_byte(b: u8) -> Option<&'static str> {
    const UPPER: [&str; 26] = [
        "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
        "S", "T", "U", "V", "W", "X", "Y", "Z",
    ];
    const LOWER: [&str; 26] = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
        "s", "t", "u", "v", "w", "x", "y", "z",
    ];
    const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    Some(match b {
        0x7F => " ",
        0x80..=0x99 => UPPER[usize::from(b - 0x80)],
        0x9A => "(",
        0x9B => ")",
        0x9C => ":",
        0x9D => ";",
        0x9E => "[",
        0x9F => "]",
        0xA0..=0xB9 => LOWER[usize::from(b - 0xA0)],
        0xBA => "é",
        0xBB => "'d",
        0xBC => "'l",
        0xBD => "'s",
        0xBE => "'t",
        0xBF => "'v",
        0xE0 => "'",
        0xE1 => "PK",
        0xE2 => "MN",
        0xE3 => "-",
        0xE4 => "'r",
        0xE5 => "'m",
        0xE6 => "?",
        0xE7 => "!",
        0xE8 => ".",
        0xEF => "♂",
        0xF0 => "$",
        0xF1 => "×",
        0xF2 => ".",
        0xF3 => "/",
        0xF4 => ",",
        0xF5 => "♀",
        0xF6..=0xFF => DIGITS[usize::from(b - 0xF6)],
        _ => return None,
    })
}

/// Decode a 0x50-terminated Gen 1 string. Unknown bytes become `?`.
pub fn decode(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        if b == TERMINATOR {
            break;
        }
        out.push_str(decode_byte(b).unwrap_or("?"));
    }
    out
}

/// Encode ASCII letters/digits/space into Gen 1 text, padded with the
/// terminator to `len` bytes. Used to build synthetic saves.
pub fn encode(s: &str, len: usize) -> Vec<u8> {
    let mut v: Vec<u8> = s
        .chars()
        .map(|c| match c {
            'A'..='Z' => 0x80 + (c as u8 - b'A'),
            'a'..='z' => 0xA0 + (c as u8 - b'a'),
            '0'..='9' => 0xF6 + (c as u8 - b'0'),
            ' ' => 0x7F,
            _ => 0xE6,
        })
        .collect();
    v.push(TERMINATOR);
    v.resize(len, TERMINATOR);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        assert_eq!(decode(&encode("RED", 11)), "RED");
        assert_eq!(decode(&encode("Ash 99", 11)), "Ash 99");
        assert_eq!(decode(&[0x8F, 0xE1, 0xE2, 0x50, 0x80]), "PPKMN");
    }
}
