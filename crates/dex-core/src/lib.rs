//! Save-file parsing and catch tracking. No GUI dependencies.

pub mod cheats;
pub mod gen1;
pub mod gen2;
pub mod items;
pub mod live;
pub mod species;
pub mod tracker;

use std::fmt;
use std::path::Path;

pub use tracker::{DexEntry, HeldMon, Location, PlayTime, Status, Summary, TrackedSave, Warning};

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    /// The file is too small to be a save of any supported generation.
    TooSmall {
        len: usize,
    },
    /// The main checksum is wrong: not an international R/B/Y or G/S/C save,
    /// corrupted, or the game was never saved.
    BadChecksum {
        stored: u16,
        computed: u16,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "could not read file: {e}"),
            Error::TooSmall { len } => {
                write!(
                    f,
                    "file is {len} bytes; a Game Boy save is at least 32768 bytes"
                )
            }
            Error::BadChecksum { stored, computed } => write!(
                f,
                "not a supported save: main checksum mismatch (stored {stored:#06x}, computed {computed:#06x}); the file is not an international Red/Blue/Yellow or Gold/Silver/Crystal save, is corrupted, or the game was never saved"
            ),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

/// Detect the generation and parse: Gen 2 by its check bytes, else Gen 1.
pub fn parse(bytes: &[u8]) -> Result<TrackedSave, Error> {
    match gen2::Game::detect(bytes).map(|g| gen2::parse(bytes, g)) {
        Some(Ok(save)) => Ok(save),
        // Check bytes matched by chance on a Gen 1 save: let Gen 1 decide.
        _ => gen1::parse(bytes),
    }
}

pub fn load(path: impl AsRef<Path>) -> Result<TrackedSave, Error> {
    parse(&std::fs::read(path)?)
}
