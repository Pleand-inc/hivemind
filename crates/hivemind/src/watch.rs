use std::time::Duration;

use hivemind_rules::{
    END, SEND_A_HEARTBEAT, TELL_THE_END, act_beside_the_process, act_without_the_process,
};

use crate::moment::Moment;
use crate::process::Process;

pub const TIME_BETWEEN_LOOKS: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Wait,
    SendAHeartbeat,
    TellTheEnd,
    End,
}

impl Act {
    const fn of(number: u8) -> Self {
        match number {
            SEND_A_HEARTBEAT => Self::SendAHeartbeat,
            TELL_THE_END => Self::TellTheEnd,
            END => Self::End,
            _ => Self::Wait,
        }
    }
}

pub struct Clock<Now, Pause> {
    pub now: Now,
    pub pause: Pause,
}

pub struct Watch {
    process: Process,
    heartbeat_was_due: Moment,
    looks_without_the_process: u64,
    tries: u64,
}

impl Watch {
    #[must_use]
    pub const fn begun_at(moment: Moment, process: Process) -> Self {
        Self {
            process,
            heartbeat_was_due: moment,
            looks_without_the_process: 0,
            tries: 0,
        }
    }

    pub fn look(&mut self, find_the_one_that_replaced_it: impl FnOnce() -> Option<Process>) {
        if self.tries > 0 {
            return;
        }
        if self.process.is_there() {
            self.looks_without_the_process = 0;
        } else if let Some(process) = find_the_one_that_replaced_it() {
            self.process = process;
            self.looks_without_the_process = 0;
        } else {
            self.looks_without_the_process += 1;
        }
    }

    #[must_use]
    pub const fn found_the_process(&self) -> bool {
        self.looks_without_the_process == 0
    }

    pub fn act_at(&mut self, now: Moment, has_to_tell: impl FnOnce() -> bool) -> Act {
        let act = Act::of(if self.found_the_process() {
            let gone = now.gone_since(&self.heartbeat_was_due);
            act_beside_the_process(
                gone.on_the_steady_clock.as_secs(),
                gone.by_the_day.as_secs(),
            )
        } else {
            act_without_the_process(self.looks_without_the_process, has_to_tell(), self.tries)
        });
        match act {
            Act::SendAHeartbeat => self.heartbeat_was_due = now,
            Act::TellTheEnd => self.tries += 1,
            Act::Wait | Act::End => {}
        }
        act
    }
}
