//! Screen time: a daily allowance of play, one for school days and one for weekends, that a
//! grown-up sets behind a PIN. This module is the bookkeeping; the app counts play into it and
//! acts on what it says.
//!
//! The card is readable on any computer, so the PIN keeps a child out of the settings rather
//! than keeping anything secret. Deleting `Config/screentime.conf` clears a forgotten PIN.

use std::path::Path;

pub const CONF: &str = "Config/screentime.conf";

/// The allowances a grown-up can pick, in minutes. `None` is no limit.
pub const STEPS: [Option<u32>; 8] = [
    Some(15),
    Some(30),
    Some(45),
    Some(60),
    Some(90),
    Some(120),
    Some(180),
    None,
];

const DAY: i64 = 86_400;
const FIVE_MINUTES: u32 = 300;
const ONE_MINUTE: u32 = 60;

/// Extra play a grown-up can hand out for today only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum More {
    Minutes(u32),
    NoLimit,
}

impl More {
    pub const ALL: [More; 4] = [
        More::Minutes(15),
        More::Minutes(30),
        More::Minutes(60),
        More::NoLimit,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    FiveMinutes,
    OneMinute,
}

impl Warning {
    pub fn words(self) -> &'static str {
        match self {
            Warning::FiveMinutes => "5 minutes left",
            Warning::OneMinute => "1 minute left",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScreenTime {
    pub on: bool,
    /// The PIN as the card keeps it: salted and hashed, never the digits themselves.
    pin: Option<String>,
    /// Minutes of play on Monday to Friday, and on Saturday and Sunday.
    pub weekday: Option<u32>,
    pub weekend: Option<u32>,
    /// The local day the counts below belong to, in days since 1970.
    day: i64,
    used: f64,
    bonus: u32,
    unlimited_today: bool,
    warned: [bool; 2],
}

impl Default for ScreenTime {
    fn default() -> ScreenTime {
        ScreenTime {
            on: false,
            pin: None,
            weekday: Some(60),
            weekend: Some(120),
            day: 0,
            used: 0.0,
            bonus: 0,
            unlimited_today: false,
            warned: [false; 2],
        }
    }
}

fn minutes(text: Option<&String>, default: Option<u32>) -> Option<u32> {
    match text.map(String::as_str) {
        Some("none") => None,
        Some(n) => n.parse().ok().or(default),
        None => default,
    }
}

/// A PIN as stored: its salt, a colon, and the hash of the two together.
fn hashed(salt: &str, digits: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(format!("slot screen time:{salt}:{digits}").as_bytes());
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    format!("{salt}:{hex}")
}

fn fresh_salt() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    h.write_u128(now.map_or(0, |d| d.as_nanos()));
    format!("{:016x}", h.finish())
}

/// Reads the card's `pin` entry. A hash is kept as it is; four plain digits, as a grown-up
/// might type into the file, are hashed so the next save no longer holds them.
fn stored_pin(entry: &str) -> Option<String> {
    let hex = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit());
    match entry.split_once(':') {
        Some((salt, hash)) if hex(salt, 16) && hex(hash, 64) => Some(entry.to_string()),
        None if is_pin(entry) => Some(hashed(&fresh_salt(), entry)),
        _ => None,
    }
}

/// A PIN is exactly four digits.
pub fn is_pin(text: &str) -> bool {
    text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit())
}

/// Moves an allowance one step along [`STEPS`], stopping at either end.
pub fn step(from: Option<u32>, up: bool) -> Option<u32> {
    let at = STEPS.iter().position(|s| *s == from).unwrap_or(3);
    let to = match up {
        true => (at + 1).min(STEPS.len() - 1),
        false => at.saturating_sub(1),
    };
    STEPS[to]
}

impl ScreenTime {
    pub fn load(root: &Path) -> ScreenTime {
        let conf = slot_store::ini::read(root, CONF);
        let base = ScreenTime::default();
        let number = |key: &str| conf.get(key).and_then(|v| v.parse::<i64>().ok());
        ScreenTime {
            on: conf.get("on").is_some_and(|v| v == "true"),
            pin: conf.get("pin").and_then(|p| stored_pin(p)),
            weekday: minutes(conf.get("weekday"), base.weekday),
            weekend: minutes(conf.get("weekend"), base.weekend),
            day: number("day").unwrap_or(0),
            used: number("used").unwrap_or(0).max(0) as f64,
            bonus: number("bonus").unwrap_or(0).clamp(0, DAY) as u32,
            unlimited_today: conf.get("unlimited_today").is_some_and(|v| v == "true"),
            warned: [false; 2],
        }
    }

    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        let show = |m: Option<u32>| m.map_or("none".to_string(), |m| m.to_string());
        let mut text = String::from("# Screen time. Delete this file to clear a forgotten PIN.\n");
        text.push_str(&format!("on = {}\n", self.on));
        if let Some(pin) = &self.pin {
            text.push_str(&format!("pin = {pin}\n"));
        }
        text.push_str(&format!("weekday = {}\n", show(self.weekday)));
        text.push_str(&format!("weekend = {}\n", show(self.weekend)));
        text.push_str(&format!("day = {}\n", self.day));
        text.push_str(&format!("used = {}\n", self.used as i64));
        text.push_str(&format!("bonus = {}\n", self.bonus));
        text.push_str(&format!("unlimited_today = {}\n", self.unlimited_today));
        let path = root.join(CONF);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        slot_store::atomic_write(&path, text.as_bytes())
    }

    pub fn has_pin(&self) -> bool {
        self.pin.is_some()
    }

    /// Takes `digits` as the PIN, keeping only a salted hash of them.
    pub fn set_pin(&mut self, digits: &str) {
        self.pin = Some(hashed(&fresh_salt(), digits));
    }

    pub fn pin_is(&self, typed: &str) -> bool {
        let Some((salt, _)) = self.pin.as_deref().and_then(|p| p.split_once(':')) else {
            return false;
        };
        self.pin.as_deref() == Some(hashed(salt, typed).as_str())
    }

    /// Starts a fresh day's count when the local date has moved on. A clock that has gone
    /// backwards keeps today's count, so winding it back earns nothing.
    pub fn roll(&mut self, wall_secs: i64) {
        let day = wall_secs.div_euclid(DAY);
        if day > self.day {
            self.day = day;
            self.used = 0.0;
            self.bonus = 0;
            self.unlimited_today = false;
            self.warned = [false; 2];
        }
    }

    fn weekend_today(&self) -> bool {
        matches!((self.day + 4).rem_euclid(7), 0 | 6)
    }

    /// Today's allowance in seconds, or `None` when nothing limits today.
    pub fn allowance(&self) -> Option<u32> {
        if !self.on || self.unlimited_today {
            return None;
        }
        let base = match self.weekend_today() {
            true => self.weekend,
            false => self.weekday,
        };
        base.map(|m| m * 60 + self.bonus)
    }

    /// Seconds of play left today, or `None` when nothing limits today.
    pub fn remaining(&self) -> Option<u32> {
        self.allowance()
            .map(|all| (f64::from(all) - self.used).max(0.0).ceil() as u32)
    }

    pub fn spent(&self) -> bool {
        self.remaining() == Some(0)
    }

    pub fn used_secs(&self) -> u32 {
        self.used as u32
    }

    /// Counts `secs` of play against today.
    pub fn count(&mut self, secs: f64) {
        if self.on {
            self.used += secs.max(0.0);
        }
    }

    /// Hands out more play for today. Minutes are counted from now, so they are worth the same
    /// whether or not today's allowance has already run out.
    pub fn grant(&mut self, more: More) {
        match more {
            More::NoLimit => self.unlimited_today = true,
            More::Minutes(m) => {
                if let Some(left) = self.remaining() {
                    let base = self.allowance().unwrap_or(0) - self.bonus;
                    let spent_to = self.used.ceil() as u32 + left;
                    self.bonus = (spent_to + m * 60).saturating_sub(base);
                }
            }
        }
        self.warned = [false; 2];
    }

    /// The warning that has just come due, each given once as the time runs down.
    pub fn due_warning(&mut self) -> Option<Warning> {
        let left = self.remaining()?;
        let (at, warning) = match left {
            0 => return None,
            l if l <= ONE_MINUTE => (1, Warning::OneMinute),
            l if l <= FIVE_MINUTES => (0, Warning::FiveMinutes),
            _ => return None,
        };
        if self.warned[at] {
            return None;
        }
        self.warned[at] = true;
        self.warned[0] = true;
        Some(warning)
    }

    /// What the shelf says about today, or `None` when nothing limits it.
    pub fn shelf_words(&self) -> Option<String> {
        let left = self.remaining()?;
        let mins = left.div_ceil(60);
        Some(match mins {
            0 => "Time's up".to_string(),
            m if m < 60 => format!("{m} min"),
            m => format!("{} h {:02}", m / 60, m % 60),
        })
    }
}

/// How an allowance reads in the settings.
pub fn step_words(minutes: Option<u32>) -> String {
    match minutes {
        None => "No Limit".to_string(),
        Some(m) if m < 60 => format!("{m} min"),
        Some(m) if m % 60 == 0 => format!("{} h", m / 60),
        Some(m) => format!("{} h {:02}", m / 60, m % 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-07 is a Monday; days since 1970.
    const MONDAY: i64 = 20_794;

    fn noon(day: i64) -> i64 {
        day * DAY + 12 * 3600
    }

    fn limited() -> ScreenTime {
        let mut s = ScreenTime {
            on: true,
            ..ScreenTime::default()
        };
        s.roll(noon(MONDAY));
        s
    }

    #[test]
    fn school_days_and_weekends_have_their_own_allowance() {
        let mut s = limited();
        assert_eq!(s.allowance(), Some(60 * 60));
        s.roll(noon(MONDAY + 4));
        assert_eq!(s.allowance(), Some(60 * 60), "Friday is a school day");
        s.roll(noon(MONDAY + 5));
        assert_eq!(s.allowance(), Some(120 * 60), "Saturday");
        s.roll(noon(MONDAY + 6));
        assert_eq!(s.allowance(), Some(120 * 60), "Sunday");
        s.weekend = None;
        assert_eq!(s.remaining(), None);
        assert!(!s.spent());
    }

    #[test]
    fn nothing_is_limited_or_counted_while_it_is_off() {
        let mut s = ScreenTime::default();
        s.roll(noon(MONDAY));
        s.count(7200.0);
        assert_eq!((s.remaining(), s.used_secs(), s.spent()), (None, 0, false));
    }

    #[test]
    fn play_runs_the_day_down_and_midnight_starts_a_new_one() {
        let mut s = limited();
        s.count(59.0 * 60.0 + 30.5);
        assert_eq!(s.remaining(), Some(30));
        s.count(600.0);
        assert!(s.spent());
        s.roll(noon(MONDAY) + 11 * 3600);
        assert!(s.spent(), "the same day gave the time back");
        s.roll(noon(MONDAY) + 12 * 3600);
        assert_eq!(s.remaining(), Some(60 * 60));
    }

    #[test]
    fn winding_the_clock_back_keeps_todays_count() {
        let mut s = limited();
        s.count(3600.0);
        s.roll(noon(MONDAY - 3));
        assert!(s.spent());
        s.roll(noon(MONDAY));
        assert!(s.spent());
    }

    #[test]
    fn more_time_is_worth_the_same_before_and_after_time_runs_out() {
        let mut s = limited();
        s.count(600.0);
        s.grant(More::Minutes(15));
        assert_eq!(s.remaining(), Some(65 * 60));

        let mut s = limited();
        s.count(5000.0);
        assert!(s.spent());
        s.grant(More::Minutes(15));
        assert_eq!(s.remaining(), Some(15 * 60));
        s.grant(More::NoLimit);
        assert_eq!(s.remaining(), None);
        s.roll(noon(MONDAY + 1));
        assert_eq!(s.remaining(), Some(60 * 60), "no limit lasted past the day");
    }

    #[test]
    fn each_warning_comes_once_and_again_after_more_time() {
        let mut s = limited();
        s.count(54.0 * 60.0);
        assert_eq!(s.due_warning(), None);
        s.count(61.0);
        assert_eq!(s.due_warning(), Some(Warning::FiveMinutes));
        assert_eq!(s.due_warning(), None);
        s.count(4.0 * 60.0);
        assert_eq!(s.due_warning(), Some(Warning::OneMinute));
        assert_eq!(s.due_warning(), None);
        s.count(120.0);
        assert_eq!(s.due_warning(), None, "a warning after time ran out");
        s.grant(More::Minutes(15));
        s.count(10.0 * 60.0 + 1.0);
        assert_eq!(s.due_warning(), Some(Warning::FiveMinutes));
    }

    #[test]
    fn a_short_grant_skips_straight_to_the_last_warning() {
        let mut s = limited();
        s.count(3600.0 - 30.0);
        assert_eq!(s.due_warning(), Some(Warning::OneMinute));
        assert_eq!(s.due_warning(), None);
    }

    #[test]
    fn the_shelf_and_the_settings_read_plainly() {
        let mut s = limited();
        assert_eq!(s.shelf_words().as_deref(), Some("1 h 00"));
        s.count(18.0 * 60.0 + 1.0);
        assert_eq!(s.shelf_words().as_deref(), Some("42 min"));
        s.count(3600.0);
        assert_eq!(s.shelf_words().as_deref(), Some("Time's up"));
        s.on = false;
        assert_eq!(s.shelf_words(), None);
        let words: Vec<String> = STEPS.iter().map(|m| step_words(*m)).collect();
        assert_eq!(
            words,
            ["15 min", "30 min", "45 min", "1 h", "1 h 30", "2 h", "3 h", "No Limit"]
        );
    }

    #[test]
    fn allowances_step_along_the_list_and_stop_at_its_ends() {
        assert_eq!(step(Some(60), true), Some(90));
        assert_eq!(step(Some(60), false), Some(45));
        assert_eq!(step(Some(15), false), Some(15));
        assert_eq!(step(Some(180), true), None);
        assert_eq!(step(None, true), None);
        assert_eq!(step(None, false), Some(180));
        assert_eq!(step(Some(7), true), Some(90), "an odd value from the file");
    }

    #[test]
    fn the_settings_and_todays_count_survive_a_restart() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(ScreenTime::load(root.path()), ScreenTime::default());
        let mut s = limited();
        s.set_pin("0420");
        s.weekend = None;
        s.count(125.0);
        s.grant(More::Minutes(30));
        s.save(root.path()).unwrap();
        let back = ScreenTime::load(root.path());
        assert_eq!(back, s);
        assert!(back.pin_is("0420") && !back.pin_is("420") && !back.pin_is("0421"));
        let kept = std::fs::read_to_string(root.path().join(CONF)).unwrap();
        assert!(
            !kept.contains("0420"),
            "the card holds the PIN itself: {kept}"
        );
        let mut other = limited();
        other.set_pin("0420");
        assert_ne!(
            other.pin, s.pin,
            "two cards with one PIN keep the same hash"
        );
        std::fs::write(
            root.path().join(CONF),
            "on = true\npin = 12a4\nweekday = soon\n",
        )
        .unwrap();
        let odd = ScreenTime::load(root.path());
        assert_eq!((odd.has_pin(), odd.weekday), (false, Some(60)));
        std::fs::write(root.path().join(CONF), "on = true\npin = 1234\n").unwrap();
        let typed = ScreenTime::load(root.path());
        assert!(
            typed.pin_is("1234"),
            "digits typed into the file are not taken as the PIN"
        );
        typed.save(root.path()).unwrap();
        let kept = std::fs::read_to_string(root.path().join(CONF)).unwrap();
        assert!(!kept.contains("1234") && ScreenTime::load(root.path()).pin_is("1234"));
        std::fs::write(root.path().join(CONF), "pin = abc:def\n").unwrap();
        assert!(!ScreenTime::load(root.path()).has_pin());
        assert!(is_pin("0000") && !is_pin("00000") && !is_pin("12 4"));
    }
}
