//! Headless check of the live-memory reader against a real game.
//!
//! `cargo run -p dex-app --release --example live_check -- game.gb game.sav`
//!
//! Boots the ROM with the save loaded (read-only: nothing is written), presses
//! Start / A to get past the title screen into "Continue", then compares the
//! live snapshot with parsing the .sav file directly.

use dex_core::live::{self, Version};
use gbc::cycles::MachineCycles;
use gbc::game_boy::GameBoy;
use gbc::joypad::JoypadButtonState;
use gbc::model::Model;
use gbc::ram::{RAM, ROM};

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(rom), Some(sav)) = (args.next(), args.next()) else {
        eprintln!("usage: live_check <rom.gb> <save.sav>");
        std::process::exit(2);
    };
    let rom = std::fs::read(rom).expect("read rom");
    let sav = std::fs::read(sav).expect("read sav");
    let color = rom[0x143] & 0x80 != 0;
    let mut gb =
        GameBoy::try_new(&rom, if color { Model::Cgb } else { Model::Sgb }).expect("load rom");
    let title = gb.core().mmu().header().title().to_owned();
    let version = Version::from_rom_title(&title).expect("a supported Pokémon ROM");
    println!("ROM title: {title:?} -> {version:?}");
    let ram = gb.dump_sram().len();
    gb.restore_sram(&sav[..ram]).expect("restore sram");
    if color {
        // Seed the cartridge RTC to day 2, 10:20:30 through the MBC3, as the app does.
        let mmu = gb.core_mut().mmu_mut();
        mmu.write(0x0000, 0x0A);
        for (r, v) in [(0x0C, 0), (0x0B, 2), (0x0A, 10), (0x09, 20), (0x08, 30)] {
            mmu.write(0x4000, r);
            mmu.write(0xA000, v);
        }
        mmu.write(0x4000, 0);
        mmu.write(0x0000, 0);
    }

    let press = |gb: &mut GameBoy, b: JoypadButtonState, frames: u32| {
        for _ in 0..frames {
            gb.hold_buttons(b);
            gb.run(MachineCycles::PER_FRAME);
        }
    };
    let idle = JoypadButtonState::default();
    let start = JoypadButtonState {
        start: true,
        ..idle
    };
    let a = JoypadButtonState { a: true, ..idle };

    // Title screen and attract-mode intro: no game is loaded yet.
    let mut early = 0;
    for _ in 0..60 {
        press(&mut gb, idle, 60);
        let wram = gb
            .core()
            .mmu()
            .read_wram_slice(live::WRAM_START, live::WRAM_SIZE)
            .unwrap()
            .to_vec();
        early += usize::from(live::snapshot(&gb.dump_sram(), &wram, version).is_some());
    }
    println!("snapshots during 60 s of intro (should be 0): {early}");
    if early > 0 {
        eprintln!("FAIL: the intro looked like a loaded game");
        std::process::exit(1);
    }
    let mut found = None;
    // Title -> menu -> Continue -> info box -> overworld.
    for (i, b) in [start, a, a, a, a].into_iter().enumerate() {
        press(&mut gb, b, 6);
        press(&mut gb, idle, 240);
        let wram = gb
            .core()
            .mmu()
            .read_wram_slice(live::WRAM_START, live::WRAM_SIZE)
            .unwrap()
            .to_vec();
        let snap = live::snapshot(&gb.dump_sram(), &wram, version);
        println!("step {i}: snapshot = {}", snap.is_some());
        if snap.is_some() {
            found = snap;
        }
    }

    let Some(live_state) = found else {
        eprintln!("FAIL: no live snapshot after Continue");
        std::process::exit(1);
    };
    let file = dex_core::parse(&sav).expect("parse sav");
    let l = &live_state.save;
    println!(
        "live: {} ID {:05} map {:?} ({:?}) | held {} owned {} seen {}",
        l.trainer,
        l.trainer_id,
        live_state.map,
        live::map_name(live_state.map, version),
        l.summary().held,
        l.summary().owned,
        l.summary().seen
    );
    println!(
        "file: {} ID {:05}                       | held {} owned {} seen {}",
        file.trainer,
        file.trainer_id,
        file.summary().held,
        file.summary().owned,
        file.summary().seen
    );
    let mut same =
        l.trainer == file.trainer && l.trainer_id == file.trainer_id && l.entries == file.entries;
    if let Some(game) = version.gen2() {
        // Clock: the seeded RTC is what the game read, and new start offsets move the game time.
        let a = game.clock();
        let r = gb.core().mmu().read_slice(a.h_rtc, 5);
        println!("game RTC: day {} {:02}:{:02}:{:02}", r[1], r[2], r[3], r[4]);
        same &= r[1] == 2 && r[2] == 10 && r[3] == 20;
        let start = dex_core::gen2::clock::start_offsets(r[1], r[2], r[3], r[4], 3, 22, 30);
        for (i, b) in start.into_iter().enumerate() {
            gb.core_mut().mmu_mut().write(a.start_day + i as u16, b);
        }
        press(&mut gb, idle, 120);
        let mmu = gb.core().mmu();
        let t = (
            mmu.read(a.cur_day) % 7,
            mmu.read(a.h_hours),
            mmu.read(a.h_minutes),
        );
        let wram = mmu
            .read_wram_slice(live::WRAM_START, live::WRAM_SIZE)
            .unwrap()
            .to_vec();
        let time = live::snapshot(&gb.dump_sram(), &wram, version).and_then(|s| s.time);
        println!("after setting Wed 22:30: {t:?}, time of day {time:?}");
        same &= t.0 == 3
            && t.1 == 22
            && (30..=31).contains(&t.2)
            && time == Some(live::TimeOfDay::Night);
    }
    // Cheat addresses: the bag must look like a bag (count, pairs, 0xFF).
    let c = dex_core::cheats::addrs(version);
    let mmu = gb.core().mmu();
    let bag = mmu.read_slice(c.bag, dex_core::cheats::BAG_LEN);
    let money = mmu.read_slice(c.money, 3);
    let n = usize::from(bag[0]);
    let bag_ok = n <= dex_core::cheats::BAG_SLOTS && bag[1 + n * 2] == 0xFF;
    println!("bag {:02X?} money {money:02X?} -> {bag_ok}", &bag[..1 + n * 2 + 1]);
    same &= bag_ok;
    println!("{}", if same { "OK: live == file" } else { "MISMATCH" });
    std::process::exit(if same { 0 } else { 1 });
}
