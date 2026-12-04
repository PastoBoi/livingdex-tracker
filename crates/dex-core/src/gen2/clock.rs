//! The Gen 2 in-game clock: game time = RTC + wStartDay/Hour/Minute/Second
//! (pret `FixTime`), weekday = wCurDay mod 7 (0 = Sunday). Setting the clock
//! = rewriting those four start bytes; the cartridge RTC is left alone.

use super::Game;

/// Addresses the clock needs (WRAM bank 1 and HRAM).
pub struct ClockAddrs {
    /// wStartDay; wStartHour, wStartMinute, wStartSecond follow.
    pub start_day: u16,
    pub cur_day: u16,
    /// hRTCDayHi; hRTCDayLo, hRTCHours, hRTCMinutes, hRTCSeconds follow
    /// (the game's last read of the RTC, refreshed every overworld frame).
    pub h_rtc: u16,
    pub h_hours: u16,
    pub h_minutes: u16,
}

impl Game {
    pub fn clock(self) -> ClockAddrs {
        let l = self.layout();
        ClockAddrs {
            start_day: l.start_day,
            cur_day: l.cur_day,
            h_rtc: l.h_rtc,
            h_hours: l.h_hours,
            h_minutes: l.h_minutes,
        }
    }

    /// Save-file offset of wStartDay (for patching a save's clock).
    pub fn start_day_save_offset(self) -> usize {
        self.layout().save(self.layout().start_day)
    }
}

/// `[wStartDay, wStartHour, wStartMinute, wStartSecond]` that make the game
/// read `weekday hour:minute:00` while the RTC shows `day_lo hh:mm:ss`.
pub fn start_offsets(
    day_lo: u8,
    rtc_h: u8,
    rtc_m: u8,
    rtc_s: u8,
    weekday: u8,
    hour: u8,
    minute: u8,
) -> [u8; 4] {
    // Same carries as FixTime: seconds -> minutes -> hours -> day.
    let sec = (60 - rtc_s % 60) % 60;
    let c1 = u8::from(rtc_s % 60 + sec >= 60);
    let min = (60 + i16::from(minute) - i16::from(rtc_m % 60) - i16::from(c1)).rem_euclid(60) as u8;
    let c2 = u8::from(rtc_m % 60 + min + c1 >= 60);
    let hr = (24 + i16::from(hour) - i16::from(rtc_h % 24) - i16::from(c2)).rem_euclid(24) as u8;
    let c3 = u8::from(rtc_h % 24 + hr + c2 >= 24);
    let day = (i16::from(weekday) - i16::from(day_lo) - i16::from(c3)).rem_euclid(7) as u8;
    [day, hr, min, sec]
}

/// What the game would compute (pret `FixTime` + `GetWeekday`): `(weekday, hour, minute)`.
pub fn game_time(day_lo: u8, rtc_h: u8, rtc_m: u8, rtc_s: u8, start: [u8; 4]) -> (u8, u8, u8) {
    let s = u16::from(rtc_s) + u16::from(start[3]);
    let m = u16::from(rtc_m) + u16::from(start[2]) + s / 60;
    let h = u16::from(rtc_h) + u16::from(start[1]) + m / 60;
    let d = u16::from(day_lo) + u16::from(start[0]) + h / 24;
    ((d & 0xFF) as u8 % 7, (h % 24) as u8, (m % 60) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_land_on_the_requested_time() {
        for (dl, h, m, s) in [
            (0, 0, 0, 0),
            (139, 23, 59, 59),
            (17, 5, 30, 1),
            (3, 12, 0, 59),
        ] {
            for (wd, hh, mm) in [(0, 0, 0), (6, 23, 59), (3, 7, 45)] {
                let start = start_offsets(dl, h, m, s, wd, hh, mm);
                assert_eq!(
                    game_time(dl, h, m, s, start),
                    (wd, hh, mm),
                    "{dl} {h}:{m}:{s}"
                );
                assert!(start[1] < 24 && start[2] < 60 && start[3] < 60 && start[0] < 7);
            }
        }
    }
}
