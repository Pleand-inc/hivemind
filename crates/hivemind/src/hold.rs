use std::time::Duration;

use hivemind_rules::is_time_for_a_start;

use crate::moment::Moment;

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

impl Hold {
    #[must_use]
    pub fn has_time_for_a_start_at(&self, now: &Moment) -> bool {
        let gone = now.gone_since(&self.asked);
        is_time_for_a_start(
            self.seconds,
            seconds_begun(gone.on_the_steady_clock),
            seconds_begun(gone.by_the_day),
        )
    }
}
