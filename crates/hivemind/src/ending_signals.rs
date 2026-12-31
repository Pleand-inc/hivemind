use std::fmt;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{SigSet, Signal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndingSignal {
    Hangup,
    Interrupt,
    Termination,
}

const ENDING: [(Signal, EndingSignal); 3] = [
    (Signal::SIGHUP, EndingSignal::Hangup),
    (Signal::SIGINT, EndingSignal::Interrupt),
    (Signal::SIGTERM, EndingSignal::Termination),
];

pub struct EndingSignals(Receiver<EndingSignal>);

impl fmt::Display for EndingSignal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Hangup => "SIGHUP",
            Self::Interrupt => "SIGINT",
            Self::Termination => "SIGTERM",
        })
    }
}

impl EndingSignal {
    fn of(signal: Signal) -> Option<Self> {
        ENDING
            .iter()
            .find(|(ending, _)| *ending == signal)
            .map(|(_, ending)| *ending)
    }

    #[must_use]
    pub const fn status(self) -> u8 {
        match self {
            Self::Hangup => 129,
            Self::Interrupt => 130,
            Self::Termination => 143,
        }
    }
}

impl EndingSignals {
    pub fn held_from_now_on() -> Result<Self, Errno> {
        let ending: SigSet = ENDING.iter().map(|(signal, _)| *signal).collect();
        ending.thread_block()?;
        let (sender, received) = channel();
        thread::spawn(move || {
            while let Ok(signal) = ending.wait() {
                if let Some(signal) = EndingSignal::of(signal)
                    && sender.send(signal).is_err()
                {
                    return;
                }
            }
        });
        Ok(Self(received))
    }

    #[must_use]
    pub fn one_within(&self, time: Duration) -> Option<EndingSignal> {
        match self.0.recv_timeout(time) {
            Ok(signal) => Some(signal),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                thread::sleep(time);
                None
            }
        }
    }
}
