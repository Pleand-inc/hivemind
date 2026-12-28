use std::env;
use std::fmt;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::thread;

use hivemind::command_line::{self, Command};
use hivemind::key;
use hivemind::moment::Moment;
use hivemind::open_files;
use hivemind::own_folder::OwnFolder;
use hivemind::record;
use hivemind::show;
use hivemind::take;
use hivemind::tell;
use hivemind::watch::Clock;
use hivemind::watcher;

enum Failure {
    NoHome,
    Key(key::Failure),
    Show(record::Failure),
    OpenFiles(open_files::Failure),
    Take(take::Failure),
    Tell(tell::Failure),
    Watch(watcher::Failure),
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
            Self::OpenFiles(cause) => cause.fmt(formatter),
            Self::Take(cause) => cause.fmt(formatter),
            Self::Tell(cause) => cause.fmt(formatter),
            Self::Watch(cause) => cause.fmt(formatter),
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

fn take_one_work(own: OwnFolder) -> Result<(), Failure> {
    open_files::close_all_but_the_standard_ones().map_err(Failure::OpenFiles)?;
    let run = take::run(own);
    for notice in run.notices {
        eprintln!("{notice}");
    }
    let printed = run
        .started
        .map_or(Ok(()), |id| print(&format!("{}\n", id.text())));
    run.end.map_err(Failure::Take)?;
    printed.map_err(Failure::NotPrinted)
}

fn say_what_was_told(end: Result<Option<tell::Notice>, tell::Failure>) -> Result<(), Failure> {
    if let Some(notice) = end.map_err(Failure::Tell)? {
        eprintln!("{notice}");
    }
    Ok(())
}

fn run(command: &Command) -> Result<(), Failure> {
    let own = own_folder()?;
    match command {
        Command::KeySet => key::set(&own, io::stdin().lock()).map_err(Failure::Key),
        Command::SessionWatch(work) => {
            let of_the_computer = Clock {
                now: Moment::now,
                pause: thread::sleep,
            };
            watcher::watch(own, work, &of_the_computer).map_err(Failure::Watch)
        }
        Command::WorkComplete(work) => {
            say_what_was_told(tell::that_a_work_is_completed(&own, work))
        }
        Command::WorkFail(work) => say_what_was_told(tell::that_a_work_failed(&own, work)),
        Command::WorkLink { work, address } => {
            say_what_was_told(tell::a_pull_request(&own, work, address))
        }
        Command::WorkShow(word) => {
            let text = show::what_a_work_asks(&own, word).map_err(Failure::Show)?;
            print(&text).map_err(Failure::NotPrinted)
        }
        Command::WorkTake => take_one_work(own),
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
