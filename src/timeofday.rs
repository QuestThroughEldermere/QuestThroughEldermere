//! Wall-clock day/night: even local hour = day, odd = night.
//! Pass 11: safe-zone sleep can force Day until the next morning hour.

use crate::character::Race;
use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayPart {
    Day,
    Night,
}

/// Local hour (0–23) at which the sleep override clears (next morning). -1 = none.
static SLEEP_WAKE_HOUR: AtomicI32 = AtomicI32::new(-1);

pub fn local_hour_now() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    local_hour(secs)
}

/// Sleep until the start of the next daylight phase (next even local hour).
/// Returns the wake hour (0–23).
pub fn sleep_until_morning() -> u32 {
    let hour = local_hour_now();
    let morning = if hour % 2 == 0 {
        (hour + 2) % 24
    } else {
        (hour + 1) % 24
    };
    SLEEP_WAKE_HOUR.store(morning as i32, Ordering::SeqCst);
    morning
}

pub fn clear_sleep_override() {
    SLEEP_WAKE_HOUR.store(-1, Ordering::SeqCst);
}

pub fn sleep_override_active() -> bool {
    SLEEP_WAKE_HOUR.load(Ordering::SeqCst) >= 0
}

pub fn current_day_part() -> DayPart {
    let hour = local_hour_now();
    let wake = SLEEP_WAKE_HOUR.load(Ordering::SeqCst);
    if wake >= 0 {
        let target = wake as u32;
        if hour == target {
            // Real morning arrived — hand back to wall clock.
            SLEEP_WAKE_HOUR.store(-1, Ordering::SeqCst);
        } else {
            return DayPart::Day;
        }
    }
    if hour % 2 == 0 {
        DayPart::Day
    } else {
        DayPart::Night
    }
}

fn local_hour(_unix_secs: u64) -> u32 {
    #[cfg(windows)]
    {
        use std::mem::MaybeUninit;
        #[repr(C)]
        struct SystemTime {
            w_year: u16,
            w_month: u16,
            w_day_of_week: u16,
            w_day: u16,
            w_hour: u16,
            w_minute: u16,
            w_second: u16,
            w_milliseconds: u16,
        }
        extern "system" {
            fn GetLocalTime(lp: *mut SystemTime);
        }
        let mut st = MaybeUninit::<SystemTime>::uninit();
        unsafe {
            GetLocalTime(st.as_mut_ptr());
            return st.assume_init().w_hour as u32;
        }
    }
    #[cfg(not(windows))]
    {
        ((_unix_secs / 3600) % 24) as u32
    }
}

/// Game-day id for shop rare refresh (changes each real hour).
pub fn game_day_id() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 3600)
        .unwrap_or(0)
}

pub fn vision_range_cells(
    perception: i32,
    race: Race,
    has_light: bool,
    armour_vision_mult: f32,
) -> f32 {
    let base = (2 * perception).max(1) as f32 * armour_vision_mult;
    match current_day_part() {
        DayPart::Day => base,
        DayPart::Night => {
            let night_frac = if race == Race::Ork { 0.60 } else { 0.30 };
            let mut v = base * night_frac;
            if has_light {
                v *= 2.0;
            }
            v.max(1.0)
        }
    }
}

pub fn day_part_label() -> &'static str {
    match current_day_part() {
        DayPart::Day => {
            if sleep_override_active() {
                "Day (slept)"
            } else {
                "Day"
            }
        }
        DayPart::Night => "Night",
    }
}
