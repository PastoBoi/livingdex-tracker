//! Partidas de la app: varias por juego, en `partidas/<nombre de la ROM>/<partida>.sav`.
//! Son copias propias; los .sav del usuario solo se leen al importarlos.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use dex_core::TrackedSave;

/// Nombre de la primera partida de cada juego.
pub const FIRST: &str = "Principal";

pub struct Slot {
    pub name: String,
    pub path: PathBuf,
    /// `None` si está vacía (partida nueva) o no se pudo leer.
    pub save: Option<TrackedSave>,
}

fn rom_stem(rom: &Path) -> String {
    rom.file_stem()
        .map_or_else(|| "partida".into(), |s| s.to_string_lossy().into_owned())
}

fn dir_for(saves_dir: &Path, rom: &Path) -> PathBuf {
    saves_dir.join(rom_stem(rom))
}

/// Partidas del juego, la más reciente primero. La primera vez crea
/// "Principal": la copia de antes (`partidas/<ROM>.sav`, de cuando había una
/// sola) o, si no, una copia del .sav junto a la ROM (o vacía).
pub fn list(saves_dir: &Path, rom: &Path) -> io::Result<Vec<Slot>> {
    let dir = dir_for(saves_dir, rom);
    if !dir.exists() {
        std::fs::create_dir_all(&dir)?;
        let first = dir.join(format!("{FIRST}.sav"));
        let legacy = saves_dir.join(format!("{}.sav", rom_stem(rom)));
        if legacy.exists() {
            std::fs::rename(&legacy, &first)?;
        } else {
            std::fs::write(
                &first,
                std::fs::read(rom.with_extension("sav")).unwrap_or_default(),
            )?;
        }
    }
    let mut slots: Vec<(SystemTime, Slot)> = std::fs::read_dir(&dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("sav")))
        .map(|path| {
            let modified = path
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            let slot = Slot {
                name: path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                save: dex_core::load(&path).ok(),
                path,
            };
            (modified, slot)
        })
        .collect();
    slots.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    Ok(slots.into_iter().map(|(_, s)| s).collect())
}

/// Crea una partida con `bytes` (vacío = partida nueva). Si el nombre ya
/// existe, añade " 2", " 3"…
pub fn create(saves_dir: &Path, rom: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let dir = dir_for(saves_dir, rom);
    std::fs::create_dir_all(&dir)?;
    let path = (1..)
        .map(|n| match n {
            1 => dir.join(format!("{name}.sav")),
            n => dir.join(format!("{name} {n}.sav")),
        })
        .find(|p| !p.exists())
        .expect("siempre hay un nombre libre");
    std::fs::write(&path, bytes)?;
    Ok(path)
}

/// Nombre libre "Partida N" para una partida nueva.
pub fn new_name(slots: &[Slot]) -> String {
    (2..)
        .map(|n| format!("Partida {n}"))
        .find(|n| slots.iter().all(|s| &s.name != n))
        .expect("siempre hay un nombre libre")
}

/// Nombre de una partida importada: el del .sav sin el nombre de la ROM
/// delante ("Rojo (Living Dex).sav" junto a "Rojo.gb" → "Living Dex").
pub fn import_name(rom: &Path, sav: &Path) -> String {
    let stem = sav.file_stem().unwrap_or_default().to_string_lossy();
    let rest = stem
        .strip_prefix(rom_stem(rom).as_str())
        .unwrap_or(&stem)
        .trim_matches(|c: char| c.is_whitespace() || "-_()[]".contains(c));
    let name = if rest.is_empty() { "Importada" } else { rest };
    name.chars().take(40).collect()
}

/// Marca la partida como la última usada (la lista se ordena por fecha).
/// El .sav junto a la ROM si `save` es "Principal": la app lo mantiene igual
/// a esa partida (lo sobrescribe al guardar; decisión del usuario 2026-12-04).
pub fn original(rom: &Path, save: &Path) -> Option<PathBuf> {
    (save.file_stem()? == FIRST).then(|| rom.with_extension("sav"))
}

/// Si el .sav original es más nuevo (se jugó en otro emulador), "Principal"
/// lo toma antes de abrir, para no pisar ese progreso. Antes de `touch`.
pub fn pull_original(rom: &Path, save: &Path) {
    let Some(orig) = original(rom, save) else {
        return;
    };
    let time = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    if orig.exists() && time(&orig) > time(save) {
        let _ = std::fs::copy(&orig, save);
    }
}

pub fn touch(path: &Path) {
    if let Ok(f) = std::fs::File::options().append(true).open(path) {
        let _ = f.set_modified(SystemTime::now());
    }
}

/// .sav de `dir` para importar: primero los que empiezan como la ROM.
pub fn importable(dir: &Path, rom: &Path) -> Vec<PathBuf> {
    let mut savs: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("sav")))
                .collect()
        })
        .unwrap_or_default();
    savs.sort_by_key(|p| (!matches_rom(rom, p), p.clone()));
    savs
}

pub fn matches_rom(rom: &Path, sav: &Path) -> bool {
    let stem = rom_stem(rom).to_lowercase();
    sav.file_stem()
        .is_some_and(|s| s.to_string_lossy().to_lowercase().starts_with(&stem))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("livingdex-slots-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn first_list_copies_the_save_next_to_the_rom_without_touching_it() {
        let roms = temp("roms");
        let saves = temp("saves");
        let rom = roms.join("Rojo.gb");
        std::fs::write(&rom, b"rom").unwrap();
        std::fs::write(roms.join("Rojo.sav"), b"original").unwrap();
        let slots = list(&saves, &rom).unwrap();
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].name, FIRST);
        assert_eq!(std::fs::read(&slots[0].path).unwrap(), b"original");
        assert_eq!(std::fs::read(roms.join("Rojo.sav")).unwrap(), b"original");
        let _ = (
            std::fs::remove_dir_all(&roms),
            std::fs::remove_dir_all(&saves),
        );
    }

    #[test]
    fn old_single_copy_becomes_the_first_slot() {
        let saves = temp("legacy");
        let rom = saves.join("no-existe").join("Azul.gb");
        std::fs::write(saves.join("Azul.sav"), b"jugada").unwrap();
        let slots = list(&saves, &rom).unwrap();
        assert_eq!(std::fs::read(&slots[0].path).unwrap(), b"jugada");
        assert!(!saves.join("Azul.sav").exists());
        let _ = std::fs::remove_dir_all(&saves);
    }

    #[test]
    fn create_never_overwrites_and_newest_comes_first() {
        let saves = temp("create");
        let rom = PathBuf::from("Rojo.gb");
        let a = create(&saves, &rom, "Nuzlocke", b"a").unwrap();
        let b = create(&saves, &rom, "Nuzlocke", b"b").unwrap();
        assert_ne!(a, b);
        assert!(b.ends_with("Nuzlocke 2.sav"));
        touch(&a);
        let slots = list(&saves, &rom).unwrap();
        assert_eq!(slots[0].path, a);
        assert_eq!(std::fs::read(&b).unwrap(), b"b");
        let _ = std::fs::remove_dir_all(&saves);
    }

    #[test]
    fn names() {
        let rom = Path::new("Pokemon - Red Version.gb");
        assert_eq!(
            import_name(rom, Path::new("Pokemon - Red Version (Living Dex).sav")),
            "Living Dex"
        );
        assert_eq!(
            import_name(rom, Path::new("Pokemon - Red Version.sav")),
            "Importada"
        );
        assert_eq!(import_name(rom, Path::new("Mew Save.sav")), "Mew Save");
        assert!(matches_rom(rom, Path::new("pokemon - red version 2.sav")));
        assert!(!matches_rom(rom, Path::new("Mew Save.sav")));
    }
}
