//! When something happened. The rules never look at a clock: a `Moment` is given to them.

use crate::record::Field;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use serde::Serialize;
use serde_json::Value;

pub const MINUTE: f64 = 60.0;
pub const HOUR: f64 = 60.0 * MINUTE;
pub const DAY: f64 = 24.0 * HOUR;

/// Seconds since 1970, as printshop's files have them.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize)]
pub struct Time(pub f64);

impl Time {
    /// The day it was where the owner lives, such as "2026-12-30".
    pub fn date(self, zone: &TimeZone) -> String {
        self.format("%Y-%m-%d", zone)
    }

    /// Written as `strftime` would. A time that no calendar has is "".
    pub fn format(self, layout: &str, zone: &TimeZone) -> String {
        self.zoned(zone).map(|at| at.strftime(layout).to_string()).unwrap_or_default()
    }

    fn zoned(self, zone: &TimeZone) -> Option<ZonedDateTime> {
        let at = Timestamp::from_microsecond((self.0 * 1e6).round_ties_even() as i64).ok()?;
        Some(at.to_zoned_datetime(zone.clone()))
    }

    /// Seconds from an earlier time to this one.
    pub fn since(self, earlier: Time) -> f64 {
        self.0 - earlier.0
    }
}

impl Field for Time {
    const KIND: &'static str = "a time in seconds";

    fn read(value: &Value) -> Option<Self> {
        value.as_f64().map(Time)
    }

    fn write(&self) -> Value {
        self.0.into()
    }
}

/// What a rule may know of the world outside: the time, where that is, and something random.
pub struct Moment<'a> {
    pub now: Time,
    pub zone: &'a TimeZone,
    pub random: &'a mut dyn FnMut(&mut [u8]),
}

impl Moment<'_> {
    pub fn today(&self) -> String {
        self.now.date(self.zone)
    }

    /// A new id of so many letters and digits, up to 32.
    pub fn date(&self) -> Date {
        self.now.zoned(self.zone).map(|now| now.date()).unwrap_or_default()
    }

    /// When this month began.
    pub fn month(&self) -> Time {
        let first = self.date().first_of_month().to_zoned_datetime(self.zone.clone());
        first.map_or(self.now, |first| Time(first.timestamp().as_second() as f64))
    }

    pub fn new_id(&mut self, length: usize) -> String {
        let mut bytes = [0; 16];
        (self.random)(&mut bytes);
        let mut id: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        id.truncate(length);
        id
    }
}

/// Whether a text looks like "2026-12-30".
pub fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes
            .iter()
            .enumerate()
            .all(|(at, byte)| if at == 4 || at == 7 { *byte == b'-' } else { byte.is_ascii_digit() })
}
