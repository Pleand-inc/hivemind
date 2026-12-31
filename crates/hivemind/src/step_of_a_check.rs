use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

use crate::line_of_the_checks::ToldCheck;
use crate::program::OutputWithoutAName;

const PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(50);
const MOST_BYTES_WRITTEN: usize = 100_000_000;
const SHELL: &str = "/bin/sh";
const ENDS_THE_GROUP_WHEN_HIVEMIND_IS_GONE: &str = r#"read -r line; kill -9 "-$1""#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    WithStatus(ExitStatus),
    PastItsLimits,
    TheCheckIsOver,
}

pub struct Step {
    program: Child,
    guard: Child,
    output: OutputWithoutAName,
    deadline: Instant,
}

fn end_the_group_of(program: &mut Child) -> io::Result<()> {
    let group = i32::try_from(program.id()).map_err(io::Error::other)?;
    match killpg(Pid::from_raw(group), Signal::SIGKILL) {
        Ok(()) | Err(_) => {}
    }
    program.wait().map(drop)
}

fn guard_of(program: &Child) -> io::Result<Child> {
    Command::new(SHELL)
        .args(["-c", ENDS_THE_GROUP_WHEN_HIVEMIND_IS_GONE, SHELL])
        .arg(program.id().to_string())
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

impl Step {
    pub fn begun_with(command: &mut Command, time: Duration) -> io::Result<Self> {
        let output = OutputWithoutAName::new()?;
        let mut program = command
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(output.for_a_program()?)
            .stderr(output.for_a_program()?)
            .spawn()?;
        let guard = match guard_of(&program) {
            Ok(guard) => guard,
            Err(cause) => {
                end_the_group_of(&mut program)?;
                return Err(cause);
            }
        };
        Ok(Self {
            program,
            guard,
            output,
            deadline: Instant::now() + time,
        })
    }

    fn end_while_the_check_goes_on(&mut self, told: &mut ToldCheck) -> io::Result<End> {
        loop {
            if let Some(status) = self.program.try_wait()? {
                return Ok(End::WithStatus(status));
            }
            let is_past_its_limits = Instant::now() >= self.deadline
                || self.output.length_until_now()? > MOST_BYTES_WRITTEN;
            if is_past_its_limits {
                return Ok(End::PastItsLimits);
            }
            if !told.goes_on() {
                return Ok(End::TheCheckIsOver);
            }
            thread::sleep(PAUSE_BETWEEN_LOOKS);
        }
    }

    pub fn end(&mut self, told: &mut ToldCheck) -> io::Result<End> {
        let end = self.end_while_the_check_goes_on(told);
        end_the_group_of(&mut self.program)?;
        self.guard.kill()?;
        self.guard.wait()?;
        end
    }

    pub fn last_of_the_output(&self, bytes: usize) -> io::Result<Vec<u8>> {
        self.output.last_written(bytes)
    }
}
