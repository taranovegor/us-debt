use std::thread;
use std::time::Duration;

use anyhow::Result;
use jiff::civil::{Time, time};
use jiff::tz::{self, TimeZone};
use jiff::{Timestamp, ZonedDateTime};

const TIME_ZONE: TimeZone = tz::get!("Europe/Berlin");
/// The US Treasury updates the debt at the end of its business day, late evening in Europe.
const RUN_TIME: Time = time(10, 0, 0, 0);

const ATTEMPTS: u32 = 6;
const RETRY_PAUSE: Duration = Duration::from_secs(10 * 60);

/// Runs the job every day at 10:00 Europe/Berlin and blocks forever.
///
/// A failed job runs again after a pause. After the last attempt it waits for the next day.
pub fn run_daily(job: impl Fn() -> Result<()>) -> Result<()> {
    loop {
        let next = next_run(&Timestamp::now().to_zoned_datetime(TIME_ZONE))?.timestamp();
        // The system clock can be adjusted during the sleep, so one sleep may end too early.
        while let Ok(left) = Duration::try_from(next.duration_since(Timestamp::now()))
            && !left.is_zero()
        {
            thread::sleep(left);
        }
        run_with_retries(&job, RETRY_PAUSE);
    }
}

fn run_with_retries(job: impl Fn() -> Result<()>, pause: Duration) {
    for attempt in 1..=ATTEMPTS {
        match job() {
            Ok(()) => {
                println!("Daily job finished");
                return;
            }
            Err(error) => eprintln!("Attempt {attempt} of {ATTEMPTS} failed: {error:#}"),
        }
        if attempt < ATTEMPTS {
            thread::sleep(pause);
        }
    }
}

/// Returns the first run time after `now`, in the time zone of `now`.
fn next_run(now: &ZonedDateTime) -> Result<ZonedDateTime> {
    let today = now.with().time(RUN_TIME).build()?;
    if today > *now {
        Ok(today)
    } else {
        Ok(now.tomorrow()?.with().time(RUN_TIME).build()?)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use anyhow::bail;

    use super::*;

    /// Returns how many times a job runs if it fails `failures` times first.
    fn count_runs(failures: u32) -> u32 {
        let runs = Cell::new(0);
        let job = || {
            runs.set(runs.get() + 1);
            if runs.get() <= failures {
                bail!("failure");
            }
            Ok(())
        };
        run_with_retries(job, Duration::ZERO);
        runs.get()
    }

    #[test]
    fn retries_until_success() {
        assert_eq!(count_runs(0), 1);
        assert_eq!(count_runs(2), 3);
    }

    #[test]
    fn gives_up_after_last_attempt() {
        assert_eq!(count_runs(u32::MAX), ATTEMPTS);
    }

    fn next_run_after(now: &str) -> String {
        let now: Timestamp = now.parse().unwrap();
        let next = next_run(&now.to_zoned_datetime(TIME_ZONE)).unwrap();
        next.timestamp().to_string()
    }

    #[test]
    fn runs_today_before_run_time() {
        assert_eq!(
            next_run_after("2026-12-30T08:59:59Z"),
            "2026-12-30T09:00:00Z"
        );
    }

    #[test]
    fn runs_tomorrow_from_run_time_on() {
        assert_eq!(
            next_run_after("2026-12-30T09:00:00Z"),
            "2026-12-31T09:00:00Z"
        );
    }

    #[test]
    fn keeps_local_time_when_clocks_change() {
        assert_eq!(
            next_run_after("2027-03-27T09:00:00Z"),
            "2027-03-28T08:00:00Z"
        );
        assert_eq!(
            next_run_after("2027-10-30T08:00:00Z"),
            "2027-10-31T09:00:00Z"
        );
    }
}
