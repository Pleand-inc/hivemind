use std::num::NonZeroU64;
use std::time::{Duration, SystemTime};

use serde::Deserialize;

use crate::moment::{Moment, millisecond_of};

const MILLISECONDS_OF_A_SECOND: u64 = 1_000;
const TIME_BETWEEN_TWO_TRIES: Duration = Duration::from_mins(1);

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(from = "NonZeroU64")]
pub enum TimeOfASession {
    #[default]
    WithoutAnEnd,
    EndsAfterSeconds(NonZeroU64),
}

impl From<NonZeroU64> for TimeOfASession {
    fn from(seconds: NonZeroU64) -> Self {
        Self::EndsAfterSeconds(seconds)
    }
}

impl TimeOfASession {
    #[must_use]
    pub fn last_millisecond_from(self, found: SystemTime) -> Option<u64> {
        match self {
            Self::WithoutAnEnd => None,
            Self::EndsAfterSeconds(seconds) => Some(
                millisecond_of(found)
                    .saturating_add(seconds.get().saturating_mul(MILLISECONDS_OF_A_SECOND)),
            ),
        }
    }
}

pub struct TriesToEndASession {
    ends_at: Option<u64>,
    last: Option<Moment>,
}

impl TriesToEndASession {
    #[must_use]
    pub const fn from_the_millisecond(ends_at: Option<u64>) -> Self {
        Self {
            ends_at,
            last: None,
        }
    }

    pub fn begin_one_at(&mut self, now: Moment) -> bool {
        let is_over = self
            .ends_at
            .is_some_and(|end| end <= millisecond_of(now.by_the_day));
        let is_soon_after_the_last = self
            .last
            .is_some_and(|last| now.gone_since(&last).on_the_steady_clock < TIME_BETWEEN_TWO_TRIES);
        let begins = is_over && !is_soon_after_the_last;
        if begins {
            self.last = Some(now);
        }
        begins
    }
}
