use std::fs::File;
use std::os::unix::fs::MetadataExt;

use crate::process::Process;

pub struct AccompaniedSession {
    pub process: Process,
    pub lock_of_the_companion: File,
}

impl AccompaniedSession {
    #[must_use]
    pub fn lost_its_companion(&self) -> bool {
        self.lock_of_the_companion
            .metadata()
            .is_ok_and(|found| found.nlink() == 0)
    }

    #[must_use]
    pub fn has_ended(&self) -> bool {
        !self.process.is_there() && !self.lost_its_companion()
    }

    #[must_use]
    pub fn goes_on(&self) -> bool {
        self.process.is_there() && !self.lost_its_companion()
    }
}
