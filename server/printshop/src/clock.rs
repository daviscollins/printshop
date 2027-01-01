//! The time, where that is, something random, and the log, which starts each line with the time.

use aws_lc_rs::rand;
use jiff::tz::TimeZone;
use rules::time::{Moment, Time};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> Time {
    Time(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |since| since.as_secs_f64()))
}

/// Fills it with something nobody can guess.
pub fn random(bytes: &mut [u8]) {
    rand::fill(bytes).expect("the system has random numbers");
}

/// Runs a rule with this moment.
pub fn with_moment<T>(run: impl FnOnce(&mut Moment) -> T) -> T {
    run(&mut Moment { now: now(), zone: &TimeZone::system(), random: &mut random })
}

pub fn new_id(length: usize) -> String {
    with_moment(|moment| moment.new_id(length))
}

/// The time as part of a file's name, such as 20261230-184500.
pub fn stamp() -> String {
    now().format("%Y%m%d-%H%M%S", &TimeZone::system())
}

pub fn log(message: impl std::fmt::Display) {
    println!("{} {message}", now().format("%Y-%m-%d %H:%M:%S", &TimeZone::system()));
}
