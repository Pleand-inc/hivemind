use std::time::{Duration, Instant, SystemTime};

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
