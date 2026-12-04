fn main() {
    // The gbc emulator core keeps large arrays inline; give the main thread a
    // 32 MiB stack on Windows (default is 1 MiB) so building it can't overflow.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:33554432");
    }
}
