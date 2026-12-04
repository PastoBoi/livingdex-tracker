//! Write a synthetic demo save for trying the app without a real game:
//! `cargo run -p dex-core --example make_demo -- demo.sav`

use dex_core::gen1::test_support::SaveBuilder;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "demo.sav".into());
    let owned: Vec<u16> = (1..=60).chain([63, 74, 92, 129, 133, 143]).collect();
    let seen: Vec<u16> = (1..=80).chain([129, 133, 143, 150]).collect();
    let bytes = SaveBuilder::new()
        .owned(&owned)
        .seen(&seen)
        .badges(0b0000_0111)
        .play_time(14, 37)
        .party(&[(6, 42), (25, 30), (143, 35), (133, 25)])
        .pc_box(0, &(1..=20).map(|d| (d, 10)).collect::<Vec<_>>())
        .pc_box(1, &(21..=35).map(|d| (d, 15)).collect::<Vec<_>>())
        .pc_box(7, &[(63, 12), (74, 14), (92, 20)])
        .daycare(129, 8)
        .build();
    std::fs::write(&path, bytes).expect("write demo save");
    println!("wrote {path}");
}
