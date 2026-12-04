//! Print a save's tracking summary: `cargo run -p dex-core --example dump -- file.sav`

use dex_core::Status;

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: dump <file.sav>");
        std::process::exit(2);
    };
    let save = match dex_core::load(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        }
    };
    let s = save.summary();
    println!(
        "{} (ID {:05}) - Gen {} {} - {}h{:02}m - {} badges",
        save.trainer,
        save.trainer_id,
        save.generation,
        save.game,
        save.play_time.hours,
        save.play_time.minutes,
        save.badges
    );
    println!(
        "Held {}/{}  Registered-not-held {}  Missing {}  (Pokedex: owned {}, seen {})",
        s.held, s.total, s.registered, s.missing, s.owned, s.seen
    );
    for w in &save.warnings {
        println!("warning: {w}");
    }
    for e in &save.entries {
        let wher: Vec<String> = e
            .held
            .iter()
            .map(|h| format!("{} Lv{}", h.location, h.level))
            .collect();
        let mark = match e.status() {
            Status::Held => "#",
            Status::Registered => "o",
            Status::Missing if e.seen => ".",
            Status::Missing => " ",
        };
        println!("[{mark}] #{:03} {:<11} {}", e.dex, e.name, wher.join(", "));
    }
}
