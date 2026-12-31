use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::printed_work::given;
use crate::program::end_before;
use crate::record_of_works::{Work, Works};
use crate::session_of_a_command::Session;

const PROGRAM: &str = "HANJI_HOLDER";
const TELL: &str = "tell";
const FOLDER: &str = "/";
const LONGEST_TELLING: Duration = Duration::from_secs(1);

#[derive(Debug, Serialize)]
pub struct Told {
    asked: String,
    place: String,
}

pub struct Terminal {
    program: PathBuf,
}

impl Told {
    #[must_use]
    pub fn of(work: &Work) -> Self {
        let asked = given(work.request.as_deref()).or_else(|| given(work.what.as_deref()));
        Self {
            asked: asked.unwrap_or_default().to_owned(),
            place: work.name.text().to_owned(),
        }
    }

    #[must_use]
    pub const fn of_no_work() -> Self {
        Self {
            asked: String::new(),
            place: String::new(),
        }
    }

    #[must_use]
    pub fn of_the_one_held_in(works: &Works) -> Option<Self> {
        let each_place_was_read = works.not_read.as_ref().is_none_or(Vec::is_empty);
        match works.yours.as_slice() {
            [listed] => Some(Self::of(&listed.work)),
            [] => each_place_was_read.then(Self::of_no_work),
            [_, _, ..] => None,
        }
    }

    #[must_use]
    pub fn unless_a_work_has(self, session: &Session) -> Option<Self> {
        session.work.is_none().then_some(self)
    }
}

fn write_all_of(text: &str, mut input: ChildStdin) -> io::Result<()> {
    input.write_all(text.as_bytes())
}

fn wait_for_the_end_of(program: &mut Child) -> io::Result<()> {
    let deadline = Instant::now() + LONGEST_TELLING;
    if end_before(deadline, program)?.is_none() {
        program.kill()?;
        program.wait()?;
    }
    Ok(())
}

impl Terminal {
    pub fn that_takes_part(variable: impl Fn(&str) -> Option<OsString>) -> Option<Self> {
        variable(PROGRAM)
            .map(PathBuf::from)
            .filter(|program| program.is_absolute())
            .map(|program| Self { program })
    }

    fn run_with(&self, input: String) -> io::Result<()> {
        let mut program = Command::new(&self.program)
            .arg(TELL)
            .current_dir(FOLDER)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let writer = program
            .stdin
            .take()
            .map(|pipe| thread::Builder::new().spawn(move || write_all_of(&input, pipe)));
        wait_for_the_end_of(&mut program)?;
        writer.transpose().map(drop)
    }

    pub fn tell(&self, told: &Told) {
        let ended = serde_json::to_string(told)
            .map_err(io::Error::from)
            .and_then(|input| self.run_with(input));
        match ended {
            Ok(()) | Err(_) => {}
        }
    }
}
