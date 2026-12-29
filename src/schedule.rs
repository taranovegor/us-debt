use std::thread;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};

const DAY: u64 = 24 * 60 * 60;
/// Seconds after midnight UTC.
const RUN_TIME: u64 = 5 * 60 * 60;

const ATTEMPTS: u32 = 6;
const RETRY_PAUSE: Duration = Duration::from_secs(10 * 60);

/// Runs the job every day at 05:00 UTC and blocks forever.
///
/// A failed job runs again after a pause. After the last attempt it waits for the next day.
pub fn run_daily(job: impl Fn() -> Result<()>) -> Result<()> {
    loop {
        let next = next_run(unix_time()?);
        // The system clock can be adjusted during the sleep, so one sleep may end too early.
        while let Some(left) = next.checked_sub(unix_time()?).filter(|left| *left > 0) {
            thread::sleep(Duration::from_secs(left));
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

fn unix_time() -> Result<u64> {
    let elapsed = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .context("the system clock is set before 1970")?;
    Ok(elapsed.as_secs())
}

/// Returns the first run time after `now`. Both are Unix times in seconds.
fn next_run(now: u64) -> u64 {
    let today = now - now % DAY + RUN_TIME;
    if today > now { today } else { today + DAY }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use anyhow::bail;

    use super::*;

    const MIDNIGHT: u64 = 20_000 * DAY;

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

    #[test]
    fn runs_today_before_run_time() {
        assert_eq!(next_run(MIDNIGHT), MIDNIGHT + RUN_TIME);
        assert_eq!(next_run(MIDNIGHT + RUN_TIME - 1), MIDNIGHT + RUN_TIME);
    }

    #[test]
    fn runs_tomorrow_from_run_time_on() {
        let tomorrow = MIDNIGHT + DAY + RUN_TIME;
        assert_eq!(next_run(MIDNIGHT + RUN_TIME), tomorrow);
        assert_eq!(next_run(MIDNIGHT + DAY - 1), tomorrow);
    }
}
