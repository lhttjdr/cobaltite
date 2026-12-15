//! The date and time which a program gets with a description of its input: stopped at `now`,
//! going on by `tick` each time the program asks, or that of the computer.

use std::cell::Cell;

use cobaltite_runtime::functions::Now;

use crate::{Clock, Description};

/// How much time has passed by what the program did.
#[derive(Default)]
pub struct Time {
    /// How often the program asked for the time, if that goes on by it.
    asked: Cell<u64>,
    /// The seconds which went by in EXEC CICS DELAY.
    pub delayed: Cell<u64>,
}

impl Time {
    /// The time, without any passing by it. `computer` is that of the computer, which is the
    /// time without a description.
    pub fn now(&self, description: Option<&Description>, computer: impl FnOnce() -> Now) -> Result<Now, String> {
        match description.map(|d| (d.now, d.tick)) {
            None => Ok(computer()),
            Some((Some(Clock::Stopped(now)), tick)) => later(now, self.asked.get() * tick as u64 + self.delayed.get()),
            Some((Some(Clock::Computer), _)) => later(computer(), self.delayed.get()),
            Some((None, _)) => Err("the program needs the date or time, but there is no `now` in the description of the input".into()),
        }
    }

    /// The time which the program asks for: each time a `tick` passes.
    pub fn ask(&self, description: Option<&Description>, computer: impl FnOnce() -> Now) -> Result<Now, String> {
        let now = self.now(description, computer)?;
        if description.is_some_and(|d| d.tick > 0) {
            self.asked.set(self.asked.get() + 1);
        }
        Ok(now)
    }
}

/// So many seconds after `now`.
fn later(now: Now, seconds: u64) -> Result<Now, String> {
    use chrono::{Datelike, Days, NaiveDate, Timelike};
    if seconds == 0 {
        return Ok(now);
    }
    let all = seconds + (now.hour as u64 * 60 + now.minute as u64) * 60 + now.second as u64;
    let first = NaiveDate::from_ymd_opt(now.year, now.month, now.day);
    let date = first.and_then(|d| d.checked_add_days(Days::new(all / 86400)));
    let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt((all % 86400) as u32, 0);
    let (Some(date), Some(time)) = (date, time) else { return Err("the time of the description went on too far".into()) };
    Ok(Now { year: date.year(), month: date.month(), day: date.day(), hour: time.hour(), minute: time.minute(), second: time.second(), ..now })
}

