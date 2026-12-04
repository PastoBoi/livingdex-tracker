//! Game Boy emulation for the "Jugar" tab, on top of the `gbc` core.
//!
//! - Runs at real speed from the UI loop (wall-clock paced).
//! - Plays sound through `cpal`.
//! - Plays on one of the app's own saves (`storage_dir/partidas/<ROM>/`, see
//!   `slots`); the user's original `.sav` is only ever read.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use dex_core::gen2::clock;
use dex_core::live::{self, LiveState, Version};
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use gbc::cycles::MachineCycles;
use gbc::game_boy::GameBoy;
use gbc::joypad::JoypadButtonState;
use gbc::model::Model;
use gbc::ram::{RAM, ROM};

pub const SCREEN_W: usize = 160;
pub const SCREEN_H: usize = 144;
/// One Game Boy frame: 70 224 cycles at 4.194304 MHz.
const FRAME_SECS: f64 = 70_224.0 / 4_194_304.0;
/// Never run more than this many frames per UI update at normal speed (e.g.
/// after a stall); fast forward multiplies it.
const MAX_FRAMES_PER_UPDATE: u32 = 4;
/// Check whether the game wrote to its save memory every this many frames.
const SAVE_CHECK_FRAMES: u64 = 60;
/// Audio queued beyond this many seconds is dropped, to keep latency low.
const MAX_AUDIO_SECS: f32 = 0.12;

/// Why a ROM couldn't be opened.
#[derive(Debug)]
pub enum OpenError {
    Read(std::io::Error),
    NotAGameBoyRom(String),
}

pub struct Emulator {
    /// Boxed: the core is large and overflowed the stack when moved around.
    gb: Box<GameBoy>,
    pub rom_path: PathBuf,
    pub title: String,
    pub version: Option<Version>,
    /// The app's own copy of the save (the only file the emulator writes).
    pub save_copy: PathBuf,
    /// The .sav next to the ROM, kept equal to the copy ("Principal" only).
    pub original: Option<PathBuf>,
    written_sram: Vec<u8>,
    pub save_error: Option<String>,
    frames: u64,
    /// Buttons tapped recently, held for a few frames so the game sees them.
    taps: JoypadButtonState,
    tap_frames: u32,
    acc: f64,
    last: Option<Instant>,
    pub paused: bool,
    /// Current speed multiplier (1 = normal; >1 while fast-forwarding).
    speed: u32,
    texture: Option<TextureHandle>,
    pixels: Vec<egui::Color32>,
    audio: Option<Audio>,
}

impl Emulator {
    pub fn speed(&self) -> u32 {
        self.speed
    }

    /// Open `rom` playing on `save_copy`, one of the app's own saves (empty or
    /// missing = new game). It is the only file the emulator writes.
    pub fn open(
        rom: &Path,
        save_copy: &Path,
        original: Option<PathBuf>,
    ) -> Result<Self, OpenError> {
        let data = std::fs::read(rom).map_err(OpenError::Read)?;
        // Color games (Gold / Silver / Crystal) in CGB mode, else SGB / DMG.
        let model = if data.get(0x143).is_some_and(|f| f & 0x80 != 0) {
            Model::Cgb
        } else if data.get(0x146) == Some(&0x03) {
            Model::Sgb
        } else {
            Model::Dmg
        };
        let mut gb = Box::new(
            GameBoy::try_new(&data, model).map_err(|e| OpenError::NotAGameBoyRom(e.to_string()))?,
        );
        let title = gb
            .core()
            .mmu()
            .header()
            .title()
            .trim_end_matches('\0')
            .to_owned();
        let version = Version::from_rom_title(&title);
        let ram_len = gb.dump_sram().len();
        let saved = std::fs::read(save_copy).unwrap_or_default();
        if saved.len() >= ram_len && ram_len > 0 {
            let _ = gb.restore_sram(&saved[..ram_len]);
        }
        if version.is_some_and(Version::is_color) {
            keep_rtc(&mut gb, save_copy, &saved[ram_len.min(saved.len())..]);
        }

        let mut emu = Self {
            written_sram: Vec::new(),
            gb,
            rom_path: rom.to_path_buf(),
            title,
            version,
            save_copy: save_copy.to_path_buf(),
            original,
            save_error: None,
            frames: 0,
            taps: JoypadButtonState::default(),
            tap_frames: 0,
            acc: 0.0,
            last: None,
            paused: false,
            speed: 1,
            texture: None,
            pixels: vec![egui::Color32::BLACK; SCREEN_W * SCREEN_H],
            audio: Audio::start(),
        };
        if let Some(a) = &emu.audio {
            emu.gb
                .core_mut()
                .mmu_mut()
                .audio_mut()
                .set_output_sample_rate(a.sample_rate);
        }
        if ram_len > 0 {
            if let Some(dir) = save_copy.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            emu.write_copy();
        }
        Ok(emu)
    }

    pub fn reset(&mut self) {
        self.flush_save();
        self.gb.reset();
    }

    /// Run as many frames as real time asks for (times `speed`, for fast
    /// forward). `held`: keys down now. `tapped`: keys pressed since the last call, even
    /// if already released; they are held for `TAP_FRAMES` emulated frames so a
    /// quick tap is never lost between frames.
    pub fn step(&mut self, held: JoypadButtonState, tapped: JoypadButtonState, speed: u32) {
        if any(tapped) {
            self.taps = or(self.taps, tapped);
            self.tap_frames = TAP_FRAMES;
        }
        let now = Instant::now();
        let dt = self
            .last
            .map_or(0.0, |l| now.duration_since(l).as_secs_f64());
        self.last = Some(now);
        if self.paused {
            self.acc = 0.0;
            return;
        }
        let speed = speed.max(1);
        if speed != self.speed {
            self.speed = speed;
            // The resampler squeezes the sound so it keeps up (it plays faster).
            self.gb
                .core_mut()
                .mmu_mut()
                .audio_mut()
                .set_emulation_speed(f64::from(speed));
        }
        let max_frames = MAX_FRAMES_PER_UPDATE * speed;
        self.acc = (self.acc + dt * f64::from(speed)).min(FRAME_SECS * f64::from(max_frames));
        let mut ran = 0;
        while self.acc >= FRAME_SECS && ran < max_frames {
            self.acc -= FRAME_SECS;
            let buttons = if self.tap_frames > 0 {
                self.tap_frames -= 1;
                or(held, self.taps)
            } else {
                self.taps = JoypadButtonState::default();
                held
            };
            self.gb.hold_buttons(buttons);
            self.gb.run(MachineCycles::PER_FRAME);
            self.frames += 1;
            ran += 1;
            self.pump_audio();
            if self.frames.is_multiple_of(SAVE_CHECK_FRAMES) {
                self.flush_save();
            }
        }
    }

    fn pump_audio(&mut self) {
        let Some(audio) = &self.audio else {
            // Still drain the core's buffer so it doesn't grow.
            let mut sink = [0f32; 2048];
            while self
                .gb
                .core_mut()
                .mmu_mut()
                .audio_mut()
                .read_samples_f32(&mut sink)
                > 0
            {}
            return;
        };
        let mut buf = [0f32; 2048];
        let mut q = audio.queue.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let n = self
                .gb
                .core_mut()
                .mmu_mut()
                .audio_mut()
                .read_samples_f32(&mut buf);
            if n == 0 {
                break;
            }
            if !audio.muted() {
                q.extend(&buf[..n * 2]);
            }
        }
        let max = (audio.sample_rate as f32 * MAX_AUDIO_SECS) as usize * 2;
        if q.len() > max {
            let extra = q.len() - max;
            q.drain(..extra);
        }
    }

    pub fn muted(&self) -> bool {
        self.audio.as_ref().is_none_or(Audio::muted)
    }

    pub fn has_audio(&self) -> bool {
        self.audio.is_some()
    }

    pub fn set_muted(&mut self, muted: bool) {
        if let Some(a) = &self.audio {
            a.set_muted(muted);
        }
    }

    /// The current screen as a texture (updated every call).
    pub fn texture(&mut self, ctx: &egui::Context) -> &TextureHandle {
        for (dst, c) in self
            .pixels
            .iter_mut()
            .zip(self.gb.core().mmu().display().iter())
        {
            let rgb = c.to_rgb();
            *dst = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        }
        let image = ColorImage::new([SCREEN_W, SCREEN_H], self.pixels.clone());
        match &mut self.texture {
            Some(t) => t.set(image, TextureOptions::NEAREST),
            None => {
                self.texture = Some(ctx.load_texture("gb-screen", image, TextureOptions::NEAREST))
            }
        }
        self.texture.as_ref().expect("texture just set")
    }

    /// What the game holds right now (party, boxes, Pokédex, current map).
    pub fn snapshot(&self) -> Option<LiveState> {
        let wram = self
            .gb
            .core()
            .mmu()
            .read_wram_slice(live::WRAM_START, live::WRAM_SIZE)
            .ok()?;
        live::snapshot(&self.gb.dump_sram(), wram, self.version?)
    }

    /// Gen 2 in-game clock `(weekday 0 = domingo, hour, minute)`, as the game
    /// computes it. `None` for other games or before a game is loaded.
    pub fn game_clock(&self) -> Option<(u8, u8, u8)> {
        let game = self.version?.gen2()?;
        self.snapshot()?;
        let a = game.clock();
        let mmu = self.gb.core().mmu();
        let weekday = mmu.read(a.cur_day) % 7;
        Some((weekday, mmu.read(a.h_hours), mmu.read(a.h_minutes)))
    }

    /// Set the Gen 2 clock to `weekday hour:minute` by rewriting the game's
    /// start offsets (in WRAM and in the app's save, so it sticks without saving).
    pub fn set_game_clock(&mut self, weekday: u8, hour: u8, minute: u8) -> Result<(), String> {
        let game = self
            .version
            .and_then(Version::gen2)
            .ok_or("Este juego no tiene reloj.")?;
        self.snapshot()
            .ok_or("Carga tu partida antes de cambiar la hora.")?;
        let a = game.clock();
        let mmu = self.gb.core_mut().mmu_mut();
        // The game data lives in WRAM bank 1; don't write while another bank is mapped.
        if mmu.read(0xFF70) & 0x07 > 1 {
            return Err("El juego está ocupado; inténtalo de nuevo en un momento.".into());
        }
        let r = mmu.read_slice(a.h_rtc, 5); // DayHi, DayLo, H, M, S
        let start = clock::start_offsets(r[1], r[2], r[3], r[4], weekday, hour, minute);
        for (i, b) in start.into_iter().enumerate() {
            mmu.write(a.start_day + i as u16, b);
        }
        // Same bytes in the save's game data, plus its checksum, if the save is valid.
        let mut sram = self.gb.dump_sram();
        if dex_core::parse(&sram).is_ok() {
            let off = game.start_day_save_offset();
            sram[off..off + 4].copy_from_slice(&start);
            dex_core::gen2::fix_checksum(&mut sram, game);
            let _ = self.gb.restore_sram(&sram);
        }
        self.flush_save();
        Ok(())
    }

    /// 99 Rare Candies (`candy`) or max money, in WRAM: they stick when the
    /// player saves in-game.
    pub fn cheat(&mut self, candy: bool) -> Result<(), String> {
        let v = self.version.ok_or("Juego no reconocido.")?;
        self.snapshot()
            .ok_or("Carga tu partida antes de usar trucos.")?;
        let a = dex_core::cheats::addrs(v);
        let mmu = self.gb.core_mut().mmu_mut();
        // Gen 2 keeps this in WRAM bank 1; don't write while another bank is mapped.
        if v.is_color() && mmu.read(0xFF70) & 0x07 > 1 {
            return Err("El juego está ocupado; inténtalo de nuevo en un momento.".into());
        }
        let (at, bytes) = if candy {
            let mut bag = mmu.read_slice(a.bag, dex_core::cheats::BAG_LEN);
            if !dex_core::cheats::give_99(&mut bag, a.rare_candy) {
                return Err("La mochila está llena.".into());
            }
            (a.bag, bag)
        } else {
            (a.money, a.max_money.to_vec())
        };
        for (i, b) in bytes.into_iter().enumerate() {
            mmu.write(at + i as u16, b);
        }
        Ok(())
    }

    /// Gen 2, outside battle: the player's map tile `(x, y)`, wPlayerDirection
    /// and the screen scroll (SCX, SCY). The tile matches the camera only when
    /// both scrolls are multiples of 16 (between steps).
    pub fn player_tile(&self) -> Option<(u8, u8, u8, u8, u8)> {
        let game = self.version?.gen2()?;
        let mmu = self.gb.core().mmu();
        let wram = mmu
            .read_wram_slice(live::WRAM_START, live::WRAM_SIZE)
            .ok()?;
        let at = |a: u16| wram[usize::from(a - live::WRAM_START)];
        let (x, dir, battle) = game.player_addrs();
        // wPlayerLastMapX/Y: the tile the camera is centred on at a step
        // boundary (wPlayerMapX already points at the next tile then).
        (at(battle) == 0).then(|| {
            (
                at(x + 2),
                at(x + 3),
                at(dir),
                mmu.read(0xFF43),
                mmu.read(0xFF42),
            )
        })
    }

    /// Write the app's save copy if the game changed its save memory.
    pub fn flush_save(&mut self) {
        let sram = self.gb.dump_sram();
        if sram.is_empty() || sram == self.written_sram {
            return;
        }
        self.written_sram = sram;
        self.write_copy();
    }

    fn write_copy(&mut self) {
        let sram = self.gb.dump_sram();
        // Write to a temp file and rename, so a crash never leaves half a save.
        let tmp = self.save_copy.with_extension("sav.tmp");
        let result =
            std::fs::write(&tmp, &sram).and_then(|()| std::fs::rename(&tmp, &self.save_copy));
        let result = result.and_then(|()| match &self.original {
            Some(o) => write_original(o, &sram),
            None => Ok(()),
        });
        self.save_error = result.err().map(|e| e.to_string());
        self.written_sram = sram;
    }
}

/// Overwrite the user's .sav with `sram`, keeping any bytes after it (the
/// emulator RTC footer). The first time, the old file goes to `.sav.livingdex.bak`.
fn write_original(path: &Path, sram: &[u8]) -> std::io::Result<()> {
    let old = std::fs::read(path).unwrap_or_default();
    if old.get(..sram.len()) == Some(sram) {
        return Ok(());
    }
    let bak = path.with_extension("sav.livingdex.bak");
    if !old.is_empty() && !bak.exists() {
        std::fs::write(&bak, &old)?;
    }
    let mut new = sram.to_vec();
    new.extend_from_slice(old.get(sram.len()..).unwrap_or_default());
    let tmp = path.with_extension("sav.tmp");
    std::fs::write(&tmp, &new).and_then(|()| std::fs::rename(&tmp, path))
}

impl Drop for Emulator {
    fn drop(&mut self) {
        self.flush_save();
    }
}

/// Frames a tapped key stays pressed for the game (Pokémon reads input once per frame).
const TAP_FRAMES: u32 = 3;

fn any(b: JoypadButtonState) -> bool {
    b.up || b.down || b.left || b.right || b.a || b.b || b.start || b.select
}

fn or(x: JoypadButtonState, y: JoypadButtonState) -> JoypadButtonState {
    JoypadButtonState {
        up: x.up || y.up,
        down: x.down || y.down,
        left: x.left || y.left,
        right: x.right || y.right,
        a: x.a || y.a,
        b: x.b || y.b,
        start: x.start || y.start,
        select: x.select || y.select,
    }
}

/// Audio output: the emulator pushes interleaved stereo f32, the device pulls.
struct Audio {
    _stream: cpal::Stream,
    queue: Arc<Mutex<VecDeque<f32>>>,
    muted: Arc<std::sync::atomic::AtomicBool>,
    sample_rate: u32,
}

impl Audio {
    fn start() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let config: cpal::StreamConfig = supported.into();
        let channels = usize::from(config.channels.max(1));
        let queue: Arc<Mutex<VecDeque<f32>>> = Arc::new(Mutex::new(VecDeque::new()));
        let q = queue.clone();
        let stream = device
            .build_output_stream(
                config,
                move |out: &mut [f32], _| {
                    let mut q = q.lock().unwrap_or_else(|e| e.into_inner());
                    for frame in out.chunks_mut(channels) {
                        let (l, r) = if q.len() >= 2 {
                            (q.pop_front().unwrap_or(0.0), q.pop_front().unwrap_or(0.0))
                        } else {
                            (0.0, 0.0)
                        };
                        match frame.len() {
                            1 => frame[0] = (l + r) * 0.5,
                            _ => {
                                frame[0] = l;
                                frame[1] = r;
                                for s in &mut frame[2..] {
                                    *s = 0.0;
                                }
                            }
                        }
                    }
                },
                |_| {},
                None,
            )
            .ok()?;
        stream.play().ok()?;
        Some(Self {
            _stream: stream,
            queue,
            muted: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sample_rate: config.sample_rate,
        })
    }

    fn muted(&self) -> bool {
        self.muted.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn set_muted(&self, m: bool) {
        self.muted.store(m, std::sync::atomic::Ordering::Relaxed);
        if m {
            self.queue.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
    }
}

/// Seconds since the Unix epoch.
fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Keep a Gen 2 cartridge clock running between sessions, like a real battery.
///
/// `<save>.rtc` holds the Unix second at which the RTC read zero. The first
/// time, it comes from the save's emulator RTC footer (VBA-M / mGBA: 5 u32
/// registers, 5 latched, then the Unix time), or else from now. The `gbc` core
/// has no API to set its clock, so the registers are written through the
/// cartridge's MBC3 interface before the game runs.
fn keep_rtc(gb: &mut GameBoy, save_copy: &Path, footer: &[u8]) {
    let now = unix_now();
    let rtc_path = save_copy.with_extension("rtc");
    let base = std::fs::read_to_string(&rtc_path)
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .or_else(|| footer_base(footer))
        .unwrap_or(now);
    let _ = std::fs::write(&rtc_path, base.to_string());
    // The game folds days into 0..140 itself (140 days = 20 weeks); doing it
    // here keeps the day counter from ever overflowing (which reads as "clock lost").
    let secs = (now - base).max(0) as u64 % (140 * 86_400);
    let days = secs / 86_400;
    let mmu = gb.core_mut().mmu_mut();
    mmu.write(0x0000, 0x0A); // enable cartridge RAM / RTC
    for (register, value) in [
        (0x0C, (days >> 8) as u8 & 1),
        (0x0B, days as u8),
        (0x0A, (secs / 3600 % 24) as u8),
        (0x09, (secs / 60 % 60) as u8),
        (0x08, (secs % 60) as u8),
    ] {
        mmu.write(0x4000, register);
        mmu.write(0xA000, value);
    }
    mmu.write(0x4000, 0);
    mmu.write(0x0000, 0);
}

/// The RTC footer some emulators append to a `.sav`: when the clock read zero.
fn footer_base(footer: &[u8]) -> Option<i64> {
    if footer.len() != 44 && footer.len() != 48 {
        return None;
    }
    let u = |i: usize| u32::from_le_bytes(footer[i * 4..i * 4 + 4].try_into().unwrap()) as i64;
    let days = u(3) | (u(4) & 1) << 8;
    let counter = days * 86_400 + u(2) * 3600 + u(1) * 60 + u(0);
    Some(u(10) - counter)
}

#[cfg(test)]
mod tests {
    #[test]
    fn write_original_keeps_footer_and_backs_up_once() {
        let d = std::env::temp_dir().join(format!("livingdex-orig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let sav = d.join("Oro.sav");
        std::fs::write(&sav, b"viejoRTC").unwrap();
        super::write_original(&sav, b"nuevo").unwrap();
        assert_eq!(std::fs::read(&sav).unwrap(), b"nuevoRTC");
        let bak = d.join("Oro.sav.livingdex.bak");
        assert_eq!(std::fs::read(&bak).unwrap(), b"viejoRTC");
        super::write_original(&sav, b"otro!").unwrap();
        assert_eq!(std::fs::read(&sav).unwrap(), b"otro!RTC");
        assert_eq!(std::fs::read(&bak).unwrap(), b"viejoRTC");
        assert_eq!(
            crate::slots::original(&d.join("Oro.gbc"), &d.join("Principal.sav")),
            Some(sav)
        );
        assert_eq!(
            crate::slots::original(&d.join("Oro.gbc"), &d.join("Otra.sav")),
            None
        );
    }
}
