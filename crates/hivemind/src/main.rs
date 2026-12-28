use std::env;
use std::fmt;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use hivemind::command_line::{self, Command};
use hivemind::key;
use hivemind::own_folder::OwnFolder;
use hivemind::show;

enum Failure {
    NoHome,
    Key(key::Failure),
    Show(show::Failure),
    NotPrinted(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHome => {
                formatter.write_str("HOME names no folder, and hivemind keeps its files in it.")
            }
            Self::Key(cause) => cause.fmt(formatter),
            Self::Show(cause) => cause.fmt(formatter),
            Self::NotPrinted(cause) => {
                write!(formatter, "The output could not be written: {cause}")
            }
        }
    }
}

fn own_folder() -> Result<OwnFolder, Failure> {
    env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(|home| OwnFolder::of(Path::new(&home)))
        .ok_or(Failure::NoHome)
}

fn print(text: &str) -> io::Result<()> {
    let mut output = io::stdout().lock();
    output.write_all(text.as_bytes())?;
    output.flush()
}

fn run(command: &Command) -> Result<(), Failure> {
    let own = own_folder()?;
    match command {
        Command::KeySet => key::set(&own, io::stdin().lock()).map_err(Failure::Key),
        Command::WorkShow(word) => {
            let text = show::what_a_work_asks(&own, word).map_err(Failure::Show)?;
            print(&text).map_err(Failure::NotPrinted)
        }
    }
}

fn status_after(command: &Command) -> ExitCode {
    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    match command_line::command_in(env::args_os()) {
        Ok(command) => status_after(&command),
        Err(answer) => {
            let status = u8::try_from(answer.exit_code()).map_or(ExitCode::FAILURE, ExitCode::from);
            answer.print().map_or(ExitCode::FAILURE, |()| status)
        }
    }
}
