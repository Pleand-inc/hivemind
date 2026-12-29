use std::env;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use hivemind::command_line::{self, Command};
use hivemind::companion::{self, Companion};
use hivemind::key;
use hivemind::living_sessions;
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
    OwnPathNotKnown(io::Error),
    Accompany(companion::Failure),
    Key(key::Failure),
    List(living_sessions::Failure),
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
            Self::OwnPathNotKnown(cause) => write!(
                formatter,
                "The path of hivemind itself could not be read: {cause}"
            ),
            Self::Accompany(cause) => cause.fmt(formatter),
            Self::Key(cause) => cause.fmt(formatter),
            Self::List(cause) => cause.fmt(formatter),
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

fn own_path() -> Result<PathBuf, Failure> {
    env::current_exe().map_err(Failure::OwnPathNotKnown)
}

fn clock_of_the_computer() -> Clock<impl Fn() -> Moment, impl Fn(Duration)> {
    Clock {
        now: Moment::now,
        pause: thread::sleep,
    }
}

fn print(text: &str) -> io::Result<()> {
    let mut output = io::stdout().lock();
    output.write_all(text.as_bytes())?;
    output.flush()
}

fn take_one_work(own: OwnFolder) -> Result<(), Failure> {
    open_files::close_all_but_the_standard_ones().map_err(Failure::OpenFiles)?;
    let run = take::run(own, own_path()?);
    for notice in run.notices {
        eprintln!("{notice}");
    }
    let printed = run
        .started
        .map_or(Ok(()), |id| print(&format!("{}\n", id.text())));
    run.end.map_err(Failure::Take)?;
    printed.map_err(Failure::NotPrinted)
}

fn accompany_the_process_with(number: u32, own: OwnFolder) -> Result<(), Failure> {
    open_files::close_all_but_the_standard_ones().map_err(Failure::OpenFiles)?;
    let companion = Companion {
        own,
        process: companion::process_with(number).map_err(Failure::Accompany)?,
        hivemind: own_path()?,
    };
    companion
        .accompany(&clock_of_the_computer())
        .map_err(Failure::Accompany)
}

fn list_the_living_sessions(own: &OwnFolder) -> Result<(), Failure> {
    let mut living = living_sessions::on_this_computer(own).map_err(Failure::List)?;
    let printed = print(&living.lines);
    let last = living.unread.pop();
    for cause in living.unread {
        eprintln!("{cause}");
    }
    if let Some(cause) = last {
        return Err(Failure::List(cause));
    }
    if living.lines.is_empty() {
        eprintln!("No session that hivemind started lives.");
    }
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
        Command::SessionAccompany(number) => accompany_the_process_with(*number, own),
        Command::SessionList => list_the_living_sessions(&own),
        Command::SessionWatch(work) => {
            watcher::watch(own, work, &clock_of_the_computer()).map_err(Failure::Watch)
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
