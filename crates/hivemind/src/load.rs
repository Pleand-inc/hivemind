use std::thread;

#[cfg(target_os = "linux")]
use crate::process_on_linux::load_of_the_last_minute;
#[cfg(target_os = "macos")]
use crate::process_on_macos::load_of_the_last_minute;

#[derive(Clone, Copy, Debug)]
pub struct Load {
    pub of_the_last_minute: f64,
    pub processors: u32,
}

impl Load {
    #[must_use]
    pub fn of_this_computer() -> Option<Self> {
        let processors = thread::available_parallelism().ok()?;
        Some(Self {
            of_the_last_minute: load_of_the_last_minute()?,
            processors: u32::try_from(processors.get()).ok()?,
        })
    }

    #[must_use]
    pub fn for_each_processor(&self) -> f64 {
        self.of_the_last_minute / f64::from(self.processors)
    }

    #[must_use]
    pub fn is_as_high_as(&self, limit: u32) -> bool {
        self.for_each_processor() >= f64::from(limit)
    }
}
