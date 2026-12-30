use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const MILLISECONDS_OF_A_SECOND: u64 = 1_000;

#[must_use]
pub fn millisecond_of(moment: SystemTime) -> u64 {
    moment.duration_since(UNIX_EPOCH).map_or(0, |gone| {
        u64::try_from(gone.as_millis()).unwrap_or(u64::MAX)
    })
}

#[must_use]
pub fn second_in_utc_of(millisecond: u64) -> Option<String> {
    let second = i64::try_from(millisecond / MILLISECONDS_OF_A_SECOND).ok()?;
    OffsetDateTime::from_unix_timestamp(second)
        .ok()?
        .format(&Rfc3339)
        .ok()
}

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub on_the_steady_clock: Instant,
    pub by_the_day: SystemTime,
}

#[derive(Clone, Copy, Debug)]
pub struct Gone {
    pub on_the_steady_clock: Duration,
    pub by_the_day: Duration,
}

impl Moment {
    #[must_use]
    pub fn now() -> Self {
        Self {
            on_the_steady_clock: Instant::now(),
            by_the_day: SystemTime::now(),
        }
    }

    #[must_use]
    pub fn gone_since(&self, earlier: &Self) -> Gone {
        Gone {
            on_the_steady_clock: self
                .on_the_steady_clock
                .saturating_duration_since(earlier.on_the_steady_clock),
            by_the_day: self
                .by_the_day
                .duration_since(earlier.by_the_day)
                .unwrap_or_default(),
        }
    }
}
