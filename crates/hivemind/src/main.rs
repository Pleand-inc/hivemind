use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, SystemTime};

use hivemind::asking;
use hivemind::command_line::{self, Command};
use hivemind::command_on_the_record;
use hivemind::companion;
use hivemind::detached;
use hivemind::event_of_a_hook::{self, Event};
use hivemind::hook;
use hivemind::identifier::Identifier;
use hivemind::kept_questions::{self, QuestionsOfAWork};
use hivemind::key;
use hivemind::living_sessions;
use hivemind::moment::{Moment, millisecond_of};
use hivemind::open_files;
use hivemind::own_folder::{self, OwnFolder};
use hivemind::own_path;
use hivemind::question::{self, OpenQuestion, Question};
use hivemind::record;
use hivemind::round::Rounds;
use hivemind::settings_of_claude_code::{self, SettingsFile};
use hivemind::show;
use hivemind::take;
use hivemind::tell;
use hivemind::watch::Clock;
use hivemind::watcher;

enum Failure {
    NoHome,
    OwnPathNotKnown(io::Error),
    Accompany(companion::Failure),
    CallNotCounted(kept_questions::Failure),
    CommandOnTheRecord(command_on_the_record::Failure),
    CompanionNotStarted(detached::Failure),
    CompanionsNotCounted(own_folder::Failure),
    CompanionsNotEnded(own_folder::Failure),
    Event(event_of_a_hook::Failure),
    Hook(hook::Failure),
    Question(question::Failure),
    QuestionNotTold(Box<Self>),
    SessionTakesNoWork(Box<Self>),
    Key(key::Failure),
    List(living_sessions::Failure),
    Show(record::Failure),
    OpenFiles(open_files::Failure),
    SettingsOfClaudeCode(settings_of_claude_code::Failure),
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
            Self::CallNotCounted(cause) => cause.fmt(formatter),
            Self::CommandOnTheRecord(cause) => cause.fmt(formatter),
            Self::CompanionNotStarted(cause) => cause.fmt(formatter),
            Self::CompanionsNotCounted(cause) => cause.fmt(formatter),
            Self::Event(cause) => cause.fmt(formatter),
            Self::Hook(cause) => cause.fmt(formatter),
            Self::Question(cause) => cause.fmt(formatter),
            Self::QuestionNotTold(cause) => write!(
                formatter,
                "This question is not told to the server, and it waits at the terminal. {cause}"
            ),
            Self::SessionTakesNoWork(cause) => {
                write!(formatter, "This session takes no work. {cause}")
            }
            Self::CompanionsNotEnded(cause) => {
                write!(formatter, "The open sessions go on taking work. {cause}")
            }
            Self::Key(cause) => cause.fmt(formatter),
            Self::List(cause) => cause.fmt(formatter),
            Self::Show(cause) => cause.fmt(formatter),
            Self::OpenFiles(cause) => cause.fmt(formatter),
            Self::SettingsOfClaudeCode(cause) => cause.fmt(formatter),
            Self::Take(cause) => cause.fmt(formatter),
            Self::Tell(cause) => cause.fmt(formatter),
            Self::Watch(cause) => cause.fmt(formatter),
            Self::NotPrinted(cause) => {
                write!(formatter, "The output could not be written: {cause}")
            }
        }
    }
}

fn folder_that_a_variable_names(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

fn home() -> Result<PathBuf, Failure> {
    folder_that_a_variable_names("HOME").ok_or(Failure::NoHome)
}

fn folder_of_claude_code() -> Result<PathBuf, Failure> {
    folder_that_a_variable_names("CLAUDE_CONFIG_DIR")
        .map_or_else(|| home().map(|home| home.join(".claude")), Ok)
}

fn settings_of_claude_code() -> Result<SettingsFile, Failure> {
    folder_of_claude_code().map(|folder| SettingsFile::in_the_folder(&folder))
}

fn own_path() -> Result<PathBuf, Failure> {
    own_path::as_it_was_called().map_err(Failure::OwnPathNotKnown)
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

fn add_the_hook() -> Result<(), Failure> {
    let settings = settings_of_claude_code()?;
    settings
        .put_the_hook_in(&own_path()?)
        .map_err(Failure::SettingsOfClaudeCode)?;
    print(&format!(
        "The hook stands in {}. The sessions of Claude Code that begin from now on take work.\n",
        settings.path().display()
    ))
    .map_err(Failure::NotPrinted)
}

fn take_the_hook_out_of_the_settings() -> Result<(), Failure> {
    settings_of_claude_code()?
        .take_the_hook_out(&own_path()?)
        .map_err(Failure::SettingsOfClaudeCode)
}

fn remove_the_hook(own: &OwnFolder) -> Result<(), Failure> {
    let taken_out = take_the_hook_out_of_the_settings();
    let ended = companion::end_each(own).map_err(Failure::CompanionsNotEnded);
    match (taken_out, ended) {
        (Err(cause), Err(another)) => {
            eprintln!("{cause}");
            Err(another)
        }
        (taken_out, ended) => taken_out.and(ended),
    }
}

fn show_the_hook(own: &OwnFolder) -> Result<(), Failure> {
    let hivemind = own_path()?;
    let program = settings_of_claude_code()?
        .program_of_the_hook(&hivemind)
        .map_err(Failure::SettingsOfClaudeCode);
    let of_the_hook = program.as_ref().map_or_else(
        |_| String::new(),
        |program| asking::line_of_the_hook(program.as_deref()),
    );
    let others = asking::lines_of_the_companions_and_the_last_round(own)
        .map_err(Failure::CompanionsNotCounted)?;
    let of_the_questions = asking::line_of_the_questions(own, &hivemind);
    print(&format!("{of_the_hook}{others}{of_the_questions}")).map_err(Failure::NotPrinted)?;
    program.map(drop)
}

fn start_the_companion_of_the_session_that_begins(
    own: impl FnOnce() -> Result<OwnFolder, Failure>,
) -> Result<(), Failure> {
    let opened = hook::process_of_a_session_that_a_person_opened(|name| env::var_os(name))
        .map_err(Failure::Hook)?;
    opened.map_or(Ok(()), |process| {
        companion::start(&own()?, &process, &own_path()?).map_err(Failure::CompanionNotStarted)
    })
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
    let hivemind = own_path()?;
    let begun = companion::process_with(number)
        .and_then(|process| companion::begin_while_the_hook_wants_it(&own, process))
        .map_err(Failure::Accompany)?;
    let Some(session) = begun else {
        return Ok(());
    };
    let rounds = Rounds {
        own,
        session,
        hivemind,
    };
    companion::accompany(&rounds, &clock_of_the_computer()).map_err(Failure::Accompany)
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

fn count_the_call_that_ran(
    work: &OsStr,
    own: impl FnOnce() -> Result<OwnFolder, Failure>,
) -> Result<(), Failure> {
    let ran_at = millisecond_of(SystemTime::now());
    let event = Event::read_from(io::stdin().lock()).map_err(Failure::Event)?;
    let call = event.call_that_ran_at(ran_at).map_err(Failure::Event)?;
    work.to_str()
        .and_then(Identifier::of)
        .map_or(Ok(()), |work| {
            QuestionsOfAWork::on_this_computer(&own()?, &work)
                .count(&call)
                .map_err(Failure::CallNotCounted)
        })
}

fn question_of_the_session(
    work: &OsStr,
    own: impl FnOnce() -> Result<OwnFolder, Failure>,
) -> Result<OpenQuestion, Failure> {
    let event = Event::read_from(io::stdin().lock()).map_err(Failure::Event)?;
    let session = hook::process_of_the_session(|name| env::var_os(name)).map_err(Failure::Hook)?;
    Question::in_the_work_called(work, event, own()?)
        .map(|question| question.in_the_session(session))
        .map_err(Failure::Question)
}

fn run(command: &Command) -> Result<(), Failure> {
    let own = || home().map(|home| OwnFolder::of(&home));
    match command {
        Command::HookAdd => add_the_hook(),
        Command::HookRemove => remove_the_hook(&own()?),
        Command::HookRun => start_the_companion_of_the_session_that_begins(own)
            .map_err(|cause| Failure::SessionTakesNoWork(Box::new(cause))),
        Command::HookShow => show_the_hook(&own()?),
        Command::KeySet => key::set(&own()?, io::stdin().lock()).map_err(Failure::Key),
        Command::QuestionAsk(work) => question_of_the_session(work, own)
            .map_err(|cause| Failure::QuestionNotTold(Box::new(cause)))?
            .put_to_the_web(print)
            .map_err(Failure::NotPrinted),
        Command::QuestionSettle(work) => match count_the_call_that_ran(work, own) {
            Ok(()) | Err(_) => Ok(()),
        },
        Command::SessionAccompany(number) => accompany_the_process_with(*number, own()?),
        Command::SessionList => list_the_living_sessions(&own()?),
        Command::SessionWatch(work) => {
            watcher::watch(own()?, work, &clock_of_the_computer()).map_err(Failure::Watch)
        }
        Command::WorkComplete(work) => {
            say_what_was_told(tell::that_a_work_is_completed(&own()?, work))
        }
        Command::WorkFail(work) => say_what_was_told(tell::that_a_work_failed(&own()?, work)),
        Command::WorkLink { work, address } => {
            say_what_was_told(tell::a_pull_request(&own()?, work, address))
        }
        Command::WorkList => {
            let list = command_on_the_record::list(&own()?, |name| env::var_os(name))
                .map_err(Failure::CommandOnTheRecord)?;
            print(&list.groups).map_err(Failure::NotPrinted)?;
            list.end.map_err(Failure::CommandOnTheRecord)
        }
        Command::WorkOnTheRecord(order) => {
            let own = own()?;
            let command = command_on_the_record::command_for(order, &own, |name| env::var_os(name))
                .map_err(Failure::CommandOnTheRecord)?;
            let written = command_on_the_record::give(command, &own, &folder_of_claude_code()?)
                .map_err(Failure::CommandOnTheRecord)?;
            print(&written).map_err(Failure::NotPrinted)
        }
        Command::WorkShow(word) => {
            let text = show::what_a_work_asks(&own()?, word).map_err(Failure::Show)?;
            print(&text).map_err(Failure::NotPrinted)
        }
        Command::WorkTake => take_one_work(own()?),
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
