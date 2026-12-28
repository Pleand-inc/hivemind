use std::fs::File;
use std::io;
use std::os::unix::fs::FileExt;
use std::process::{Child, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(20);

pub struct OutputWithoutAName(File);

impl OutputWithoutAName {
    pub fn new() -> io::Result<Self> {
        tempfile::tempfile().map(Self)
    }

    pub fn for_a_program(&self) -> io::Result<Stdio> {
        self.0.try_clone().map(Stdio::from)
    }

    pub fn written_until_now(&self) -> io::Result<Vec<u8>> {
        let length = usize::try_from(self.0.metadata()?.len()).map_err(io::Error::other)?;
        let mut written = vec![0; length];
        self.0.read_exact_at(&mut written, 0)?;
        Ok(written)
    }
}

pub fn end_before(deadline: Instant, program: &mut Child) -> io::Result<Option<ExitStatus>> {
    loop {
        let is_late = Instant::now() >= deadline;
        if let Some(status) = program.try_wait()? {
            return Ok(Some(status));
        }
        if is_late {
            return Ok(None);
        }
        thread::sleep(PAUSE_BETWEEN_LOOKS);
    }
}
