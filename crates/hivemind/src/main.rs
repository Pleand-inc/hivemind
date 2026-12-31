use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use hivemind::answer_of_a_hook::AnswerAtAStart;
use hivemind::appended_parts;
use hivemind::asking;
use hivemind::check_on_another_computer;
use hivemind::cleared_sessions::{self, Note};
use hivemind::command_line::{self, Command};
use hivemind::command_on_the_record;
use hivemind::companion;
use hivemind::detached;
use hivemind::ended_sessions;
use hivemind::ending_signals::EndingSignals;
use hivemind::event_of_a_hook::{self, Event};
use hivemind::following::{Followed, ReadWorks};
use hivemind::hook::{self, Opened};
use hivemind::identifier::Identifier;
use hivemind::input_of_a_hook::{Start, WhatHappened};
use hivemind::kept_questions::{self, QuestionsOfAWork};
use hivemind::key::{self, Key};
use hivemind::leaving;
use hivemind::living_sessions;
use hivemind::load::Load;
use hivemind::moment::{Moment, millisecond_of};
use hivemind::newest_commit;
use hivemind::notice_for_a_person::{self, Cause};
use hivemind::one_line::in_one_line;
use hivemind::open_files;
use hivemind::own_folder::{self, OwnFolder};
use hivemind::own_path;
use hivemind::process::Process;
use hivemind::question::{self, OpenQuestion, Question};
use hivemind::record;
use hivemind::reminder;
use hivemind::requests::Server;
use hivemind::round::Rounds;
use hivemind::run_of_a_check;
use hivemind::session_of_a_command::{Session, session_of_claude_code, session_that_runs_it};
use hivemind::settings::{self, Settings};
use hivemind::settings_of_claude_code::{self, SettingsFile};
use hivemind::show;
use hivemind::take;
use hivemind::tell;
use hivemind::terminal_of_a_session::{Terminal, Told};
use hivemind::update;
use hivemind::watch::Clock;
use hivemind::watcher;
use nix::errno::Errno;

enum Failure {
    OwnFolderNotKnown(own_folder::Failure),
    OwnPathNotKnown(own_path::Failure),
    Accompany(companion::Failure),
    CallNotCounted(kept_questions::Failure),
    Check(run_of_a_check::Failure),
    CheckEnded(check_on_another_computer::End),
    CheckWithoutAnEnd(Box<check_on_another_computer::Failure>),
    CommandOnTheRecord(command_on_the_record::Failure),
    PartsNotAppended(appended_parts::Failure),
    CompanionNotStarted(detached::Failure),
    CompanionsNotCounted(own_folder::Failure),
    CompanionsNotEnded(own_folder::Failure),
    Event(event_of_a_hook::Failure),
    Hook(hook::Failure),
    Question(question::Failure),
    QuestionNotTold(Box<Self>),
    SessionNotKnown(hook::Failure),
    AnswerNotPutIntoJson(serde_json::Error),
    Key(key::Failure),
    Leaving(leaving::Failure),
    LeavingNotSent(Box<Self>),
    List(living_sessions::Failure),
    NewestCommit(newest_commit::Failure),
    NotDetached(Errno),
    Show(record::Failure),
    OpenFiles(open_files::Failure),
    SettingsOfClaudeCode(settings_of_claude_code::Failure),
    SignalsNotHeld(Errno),
    Take(take::Failure),
    Tell(tell::Failure),
    Update(update::Failure),
    Watch(watcher::Failure),
    NotPrinted(io::Error),
}

struct Telling {
    reminder: String,
    notice: Option<String>,
    to_the_terminal: Option<Told>,
}

struct ToldToAPerson {
    on_the_companion: Option<String>,
    telling: Option<Telling>,
}

struct SaidAtAStart {
    answer: AnswerAtAStart,
    to_the_terminal: Option<Told>,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnFolderNotKnown(cause) | Self::CompanionsNotCounted(cause) => {
                cause.fmt(formatter)
            }
            Self::OwnPathNotKnown(cause) => cause.fmt(formatter),
            Self::Accompany(cause) => cause.fmt(formatter),
            Self::CallNotCounted(cause) => cause.fmt(formatter),
            Self::Check(cause) => cause.fmt(formatter),
            Self::CheckEnded(end) => end.fmt(formatter),
            Self::CheckWithoutAnEnd(cause) => cause.fmt(formatter),
            Self::SignalsNotHeld(cause) => write!(
                formatter,
                "The signals that end the command could not be waited for: {cause}"
            ),
            Self::NotDetached(cause) => write!(
                formatter,
                "The run of the check could not leave the terminal: {cause}"
            ),
            Self::CommandOnTheRecord(cause) => cause.fmt(formatter),
            Self::PartsNotAppended(cause) => cause.fmt(formatter),
            Self::CompanionNotStarted(cause) => cause.fmt(formatter),
            Self::Event(cause) => cause.fmt(formatter),
            Self::Hook(cause) => cause.fmt(formatter),
            Self::Question(cause) => cause.fmt(formatter),
            Self::QuestionNotTold(cause) => write!(
                formatter,
                "This question is not told to the server, and it waits at the terminal. {cause}"
            ),
            Self::SessionNotKnown(cause) => write!(
                formatter,
                "This session takes no work, and it is not told its works. {cause}"
            ),
            Self::AnswerNotPutIntoJson(cause) => write!(
                formatter,
                "The answer to Claude Code could not be put into JSON: {cause}"
            ),
            Self::CompanionsNotEnded(cause) => {
                write!(formatter, "The open sessions go on taking work. {cause}")
            }
            Self::Key(cause) => cause.fmt(formatter),
            Self::Leaving(cause) => cause.fmt(formatter),
            Self::LeavingNotSent(cause) => {
                formatter.write_str(&leaving::line_when_nothing_was_sent(cause))
            }
            Self::List(cause) => cause.fmt(formatter),
            Self::NewestCommit(cause) => cause.fmt(formatter),
            Self::Show(cause) => cause.fmt(formatter),
            Self::OpenFiles(cause) => cause.fmt(formatter),
            Self::SettingsOfClaudeCode(cause) => cause.fmt(formatter),
            Self::Take(cause) => cause.fmt(formatter),
            Self::Tell(cause) => cause.fmt(formatter),
            Self::Update(cause) => cause.fmt(formatter),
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

fn home() -> Result<PathBuf, own_folder::Failure> {
    folder_that_a_variable_names("HOME").ok_or(own_folder::Failure::NoHome)
}

fn own_folder() -> Result<OwnFolder, own_folder::Failure> {
    home().map(|home| OwnFolder::of(&home))
}

fn folder_of_claude_code() -> Result<PathBuf, Failure> {
    folder_that_a_variable_names("CLAUDE_CONFIG_DIR")
        .map_or_else(|| home().map(|home| home.join(".claude")), Ok)
        .map_err(Failure::OwnFolderNotKnown)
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
        "The hook stands in {}. The sessions of Claude Code that begin from now on take work and are told the works that they hold. The server learns of each whether it works or waits. The works of a session that its person leaves at the prompt are let go of.\n",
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
    let programs = settings_of_claude_code()?
        .programs_of_the_hook(&hivemind)
        .map_err(Failure::SettingsOfClaudeCode);
    let of_the_hook = programs
        .as_ref()
        .map_or_else(|_| String::new(), asking::lines_of_the_hook);
    let others =
        asking::lines_on_what_the_companions_do(own).map_err(Failure::CompanionsNotCounted)?;
    let of_the_questions = asking::line_of_the_questions(own, &hivemind);
    print(&format!("{of_the_hook}{others}{of_the_questions}")).map_err(Failure::NotPrinted)?;
    programs.map(drop)
}

fn line_on_the_work_of(session: &Session) -> Result<String, own_path::Failure> {
    session.work.as_ref().map_or_else(
        || Ok(String::new()),
        |work| own_path::as_it_was_called().map(|hivemind| reminder::line_on(work, &hivemind)),
    )
}

fn server_with(
    settings: Result<Settings, settings::Failure>,
    key: Result<Key, key::Failure>,
) -> Result<Server, Cause> {
    let settings = settings.map_err(Cause::Settings)?;
    key.map(|key| Server::at(settings.server, key))
        .map_err(Cause::Key)
}

fn telling_without_the_works(line_before: &str, cause: &Cause) -> Telling {
    Telling {
        reminder: format!("{line_before}{}", reminder::line_without_the_works(cause)),
        notice: notice_for_a_person::line_on(cause, SystemTime::now()),
        to_the_terminal: None,
    }
}

fn telling_to(
    session: &Session,
    line_on_the_following: &str,
    read: Result<ReadWorks, Cause>,
) -> Telling {
    let line_on_the_work = line_on_the_work_of(session);
    let line_before = format!(
        "{line_on_the_following}{}",
        line_on_the_work.as_deref().unwrap_or_default()
    );
    match read.and_then(|read| {
        line_on_the_work
            .map(|_| read)
            .map_err(Cause::OwnPathNotKnown)
    }) {
        Ok(read) => Telling {
            to_the_terminal: Told::of_the_one_held_in(&read.works)
                .and_then(|told| told.unless_a_work_has(session)),
            reminder: reminder::with_the_works(&line_before, read.works, read.read_at),
            notice: None,
        },
        Err(cause) => telling_without_the_works(&line_before, &cause),
    }
}

fn notes_before(session: &Session, process: &Process, own: &OwnFolder) -> Option<Vec<Note>> {
    session.work.is_none().then(|| {
        cleared_sessions::that_a_following_names(&session.of_claude_code, process, own)
            .unwrap_or_default()
    })
}

fn telling_of_the_session(
    own: &OwnFolder,
    is_opened_by_a_person: bool,
    cleared_in: Option<&Process>,
) -> Option<Telling> {
    let settings = settings::of_this_computer(own);
    let key = key::of_this_computer(own);
    let is_told_its_works = !settings.as_ref().is_ok_and(|settings| !settings.remind);
    let cleared_in = cleared_in.filter(|_| !leaving::is_not_set_up(&settings, &key));
    let session = session_that_runs_it(own, |name| env::var_os(name));
    let mut server = server_with(settings, key);
    let mut followed = session
        .as_ref()
        .ok()
        .zip(cleared_in)
        .and_then(|(session, process)| {
            let notes = notes_before(session, process, own)?;
            let server = server.as_mut().map_err(|cause| &*cause);
            Some(Followed::by(&session.of_claude_code, notes, server))
        })
        .unwrap_or_else(|| Followed::that_sent_nothing(String::new()));
    let telling = is_told_its_works
        .then(|| reminder::session_that_is_told(session, is_opened_by_a_person))
        .flatten()
        .map(|told| match told {
            Ok(session) => {
                let read = server.and_then(|mut server| {
                    followed
                        .works_of(session.at_the_server(), &mut server)
                        .map_err(|cause| Cause::NoListAtTheAddressIn(settings::file_of(own), cause))
                });
                telling_to(&session, &followed.line, read)
            }
            Err(cause) => telling_without_the_works("", &Cause::SessionNotKnown(cause)),
        });
    go_on_also_when_it_failed(&cleared_sessions::take_away(&followed.settled, own));
    telling
}

const fn go_on_also_when_it_failed<Cause>(done: &Result<(), Cause>) {
    match done {
        Ok(()) | Err(_) => {}
    }
}

fn take_notes_away_at(start: Start, own: &OwnFolder) {
    let session = session_of_claude_code(|name| env::var_os(name)).ok();
    if let Some(session) = &session {
        go_on_also_when_it_failed(&ended_sessions::take_away_those_of(session, own));
    }
    let done = match start {
        Start::AfterAClear => cleared_sessions::take_away_those_of_processes_that_are_gone(own),
        Start::AfterACompaction | Start::Another => session.map_or(Ok(()), |session| {
            cleared_sessions::take_away_those_of(&session, own)
        }),
    };
    go_on_also_when_it_failed(&done);
}

fn session_that_a_person_opened(own: &OwnFolder) -> Option<(Process, Identifier)> {
    let opened = hook::how_the_session_was_opened(|name| env::var_os(name));
    let session = session_that_runs_it(own, |name| env::var_os(name)).ok()?;
    match opened {
        Ok(Opened::ByAPerson(process)) if session.work.is_none() => {
            Some((process, session.of_claude_code))
        }
        Ok(_) | Err(_) => None,
    }
}

fn keep_a_note_of_the_cleared_session(own: &OwnFolder) {
    if let Some((process, session)) = session_that_a_person_opened(own) {
        go_on_also_when_it_failed(&cleared_sessions::keep(own, process, &session));
    }
}

fn keep_a_note_of_an_end_through_a_bridge(own: &OwnFolder) {
    if let Some((process, session)) = session_that_a_person_opened(own)
        && hook::is_reached_through_a_bridge(&process).is_ok_and(|is_so| is_so)
    {
        go_on_also_when_it_failed(&ended_sessions::keep(own, &process, &session));
    }
}

fn line_on_a_companion_that_did_not_begin(cause: &impl fmt::Display) -> String {
    in_one_line(&format!("This session takes no work. {cause}"))
}

fn begin_the_companion_and_tell(own: &OwnFolder, process: &Process, start: Start) -> ToldToAPerson {
    let begun = own_path().and_then(|hivemind| {
        companion::start(own, process, &hivemind).map_err(Failure::CompanionNotStarted)
    });
    ToldToAPerson {
        on_the_companion: begun
            .err()
            .map(|cause| line_on_a_companion_that_did_not_begin(&cause)),
        telling: telling_of_the_session(
            own,
            true,
            (start == Start::AfterAClear).then_some(process),
        ),
    }
}

fn told_without_a_home(cause: own_folder::Failure) -> ToldToAPerson {
    ToldToAPerson {
        on_the_companion: Some(line_on_a_companion_that_did_not_begin(&cause)),
        telling: Some(telling_without_the_works(
            "",
            &Cause::OwnFolderNotKnown(cause),
        )),
    }
}

impl SaidAtAStart {
    fn to_the_session_alone(reminder: Option<String>) -> Self {
        Self {
            answer: AnswerAtAStart::of(reminder, &[]),
            to_the_terminal: None,
        }
    }
}

impl ToldToAPerson {
    fn said(self, start: Start) -> SaidAtAStart {
        let (reminder, notice, to_the_terminal) =
            self.telling.map_or((None, None, None), |telling| {
                (
                    Some(telling.reminder),
                    telling.notice,
                    telling.to_the_terminal,
                )
            });
        let notice = notice.filter(|_| start != Start::AfterACompaction);
        let lines: Vec<_> = self.on_the_companion.into_iter().chain(notice).collect();
        SaidAtAStart {
            answer: AnswerAtAStart::of(reminder, &lines),
            to_the_terminal,
        }
    }
}

fn terminal_of_this_session() -> Option<Terminal> {
    Terminal::that_takes_part(|name| env::var_os(name))
}

fn answer_at_the_start_of_a_session(start: Start) -> Result<(), Failure> {
    let opened = hook::how_the_session_was_opened(|name| env::var_os(name));
    let own = own_folder();
    if let Ok(own) = &own
        && !matches!(opened, Ok(Opened::InTheCloud))
    {
        take_notes_away_at(start, own);
    }
    let said = match (opened.map_err(Failure::SessionNotKnown)?, own) {
        (Opened::InTheCloud, _) | (Opened::ByNoPerson, Err(_)) => {
            SaidAtAStart::to_the_session_alone(None)
        }
        (Opened::ByNoPerson, Ok(own)) => {
            let telling = telling_of_the_session(&own, false, None);
            SaidAtAStart::to_the_session_alone(telling.map(|telling| telling.reminder))
        }
        (Opened::ByAPerson(process), Ok(own)) => {
            begin_the_companion_and_tell(&own, &process, start).said(start)
        }
        (Opened::ByAPerson(_), Err(cause)) => told_without_a_home(cause).said(start),
    };
    let output = said
        .answer
        .output()
        .map_err(Failure::AnswerNotPutIntoJson)?;
    print(&output).map_err(Failure::NotPrinted)?;
    if let (Some(told), Some(terminal)) = (said.to_the_terminal, terminal_of_this_session()) {
        terminal.tell(&told);
    }
    Ok(())
}

fn tell_the_terminal_after_a_command(told: &Told) {
    if let Some(terminal) = terminal_of_this_session()
        && hook::is_known_to_be_opened_by_a_person(|name| env::var_os(name))
    {
        terminal.tell(told);
    }
}

fn tell_that_the_person_left(
    own: impl FnOnce() -> Result<OwnFolder, Failure>,
) -> Result<(), Failure> {
    let opened = hook::how_the_session_was_opened(|name| env::var_os(name));
    if leaving::nobody_was_there(&opened) {
        return Ok(());
    }
    let own = own().map_err(|cause| Failure::LeavingNotSent(Box::new(cause)))?;
    leaving::tell_the_server(&own, opened, |name| env::var_os(name)).map_err(Failure::Leaving)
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

fn run_a_check_on_another_computer(
    order: &check_on_another_computer::Order,
    own: &OwnFolder,
) -> Result<(), Failure> {
    let without_an_end = |cause| Failure::CheckWithoutAnEnd(Box::new(cause));
    let signals = EndingSignals::held_from_now_on().map_err(Failure::SignalsNotHeld)?;
    let mut check =
        check_on_another_computer::made_for(order, own, &signals).map_err(without_an_end)?;
    let clock = Clock {
        now: Instant::now,
        pause: |time| signals.one_within(time),
    };
    let end = check
        .end(&clock, &mut |line| eprintln!("{line}"))
        .map_err(without_an_end)?;
    print(&end.output).map_err(Failure::NotPrinted)?;
    if end.status() == 0 {
        eprintln!("{end}");
        Ok(())
    } else {
        Err(Failure::CheckEnded(end))
    }
}

fn take_one_check(own: &OwnFolder) -> Result<(), Failure> {
    open_files::close_all_but_the_standard_ones().map_err(Failure::OpenFiles)?;
    detached::detach().map_err(Failure::NotDetached)?;
    let home = home().map_err(Failure::OwnFolderNotKnown)?;
    let notice = run_of_a_check::run(own, home).map_err(Failure::Check)?;
    eprintln!("{notice}");
    Ok(())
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
        load: Load::of_this_computer,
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
    let own = || own_folder().map_err(Failure::OwnFolderNotKnown);
    match command {
        Command::BranchShow { repository, branch } => {
            let commit = newest_commit::of_the_branch(branch, repository, &own()?)
                .map_err(Failure::NewestCommit)?;
            print(&format!("{commit}\n")).map_err(Failure::NotPrinted)
        }
        Command::CheckRun(order) => run_a_check_on_another_computer(order, &own()?),
        Command::CheckTake => take_one_check(&own()?),
        Command::HookAdd => add_the_hook(),
        Command::HookRemove => remove_the_hook(&own()?),
        Command::HookRun => match WhatHappened::read_from(io::stdin().lock()) {
            WhatHappened::Start(start) => answer_at_the_start_of_a_session(start),
            WhatHappened::ThePersonLeft => tell_that_the_person_left(own),
            WhatHappened::ThePersonClearedIt => {
                if let Ok(own) = own_folder() {
                    keep_a_note_of_the_cleared_session(&own);
                }
                Ok(())
            }
            WhatHappened::ItWasEndedFromOutside => {
                if let Ok(own) = own_folder() {
                    keep_a_note_of_an_end_through_a_bridge(&own);
                }
                Ok(())
            }
            WhatHappened::AnotherEnd => Ok(()),
        },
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
        Command::Update(version) => home()
            .map_err(Failure::OwnFolderNotKnown)
            .and_then(|home| update::to(*version, &home).map_err(Failure::Update)),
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
        Command::WorkAppend(order) => {
            let own = own()?;
            let request = command_on_the_record::command_for(order, &own, |name| env::var_os(name))
                .map_err(Failure::CommandOnTheRecord)?;
            let mut server =
                command_on_the_record::server_of(&own).map_err(Failure::CommandOnTheRecord)?;
            let text =
                appended_parts::append(request, &mut server).map_err(Failure::PartsNotAppended)?;
            print(&text).map_err(Failure::NotPrinted)
        }
        Command::WorkOnTheRecord(order) => {
            let own = own()?;
            let command = command_on_the_record::command_for(order, &own, |name| env::var_os(name))
                .map_err(Failure::CommandOnTheRecord)?;
            let written = command_on_the_record::give(command, &own, &folder_of_claude_code()?)
                .map_err(Failure::CommandOnTheRecord)?;
            print(&written.text).map_err(Failure::NotPrinted)?;
            if let Some(told) = written.told_to_the_terminal {
                tell_the_terminal_after_a_command(&told);
            }
            Ok(())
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
        Err(Failure::Update(update::Failure::ToldByTheScript)) => ExitCode::FAILURE,
        Err(failure) => {
            eprintln!("{failure}");
            if let Failure::CheckEnded(end) = failure {
                ExitCode::from(end.status())
            } else if let Failure::CheckWithoutAnEnd(cause) = failure {
                ExitCode::from(cause.status())
            } else {
                ExitCode::FAILURE
            }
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
