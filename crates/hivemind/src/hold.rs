use std::time::{Duration, Instant, SystemTime};

use hivemind_rules::is_time_for_a_start;

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub on_the_steady_clock: Instant,
    pub by_the_day: SystemTime,
}

#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub seconds: u64,
    pub asked: Moment,
}

const fn seconds_begun(gone: Duration) -> u64 {
    let has_begun_another = gone.subsec_nanos() > 0;
    if has_begun_another {
        gone.as_secs().saturating_add(1)
    } else {
        gone.as_secs()
    }
}

impl Moment {
    #[must_use]
    pub fn now() -> Self {
        Self {
            on_the_steady_clock: Instant::now(),
            by_the_day: SystemTime::now(),
        }
    }
}

impl Hold {
    #[must_use]
    pub fn has_time_for_a_start_at(&self, now: &Moment) -> bool {
        let gone = now
            .on_the_steady_clock
            .saturating_duration_since(self.asked.on_the_steady_clock);
        let gone_by_the_day = now
            .by_the_day
            .duration_since(self.asked.by_the_day)
            .unwrap_or_default();
        is_time_for_a_start(
            self.seconds,
            seconds_begun(gone),
            seconds_begun(gone_by_the_day),
        )
    }
}
