#![cfg(test)]

mod after_commands;
mod at_a_start;
mod failed;
mod limit;
mod program;
mod sessions;
mod silent_commands;
mod silent_starts;
mod texts;
mod without_a_path;

use std::fmt;
use std::fs;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::NamedTempFile;

use crate::agent::TestAgent;
use crate::companions::{OpenSession, hook_of, variables_of_a_hook};
use crate::computer::PROGRAM;
use crate::processes::output_before_the_longest_wait;
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::{Act, CLAIM, NAME, S, command_in_the_session};
use crate::telling_a_session_its_works::{Start, at_the_time_of_the_scenarios};
use crate::terminal::{HOLDER, TestTerminal, Told, told};

const MOVE_IT: &str = r#","request":"Move it""#;
const OIL_IT: &str = r#","request":"Oil it""#;
const OIL_THE_LIFT: &str = "oil-the-lift";
const ONE_OF_ANOTHER_AND_ONE_OF_NONE: &str = r#""others":[{"name":"paint-the-door","holder":{"session":"0a1b2c3d"}}],"free":[{"name":"sweep-the-floor"}]"#;
const MOST_COMMANDS_OF_A_TEST: usize = 4;

struct Tab {
    start: Start,
    terminal: TestTerminal,
}

#[derive(PartialEq, Eq)]
struct Printed {
    status: Option<i32>,
    output: String,
    errors: String,
}

impl fmt::Debug for Printed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?} {} characters {:.2000} {:.2000}",
            self.status,
            self.output.len(),
            self.output,
            self.errors
        )
    }
}

struct Lasted {
    printed: Printed,
    time: Duration,
}

fn the_work_with(texts: &str) -> String {
    format!(r#"{{"name":"{NAME}"{texts}}}"#)
}

fn list_with(yours: &str, beside: &str) -> String {
    format!(r#"{{"yours":[{yours}],{ONE_OF_ANOTHER_AND_ONE_OF_NONE}{beside}}}"#)
}

fn told_move_it() -> Told {
    told("Move it", NAME)
}

fn without_the_time_of_the_reading(output: String) -> String {
    if output.contains("as hivemind read it at ") {
        at_the_time_of_the_scenarios(&output)
    } else {
        output
    }
}

fn printed_and_lasted(command: &mut Command) -> Lasted {
    let [output, errors] = [(); 2].map(|()| NamedTempFile::new().unwrap());
    let start = Instant::now();
    let started = command
        .stdin(Stdio::null())
        .stdout(output.reopen().unwrap())
        .stderr(errors.reopen().unwrap())
        .spawn()
        .unwrap();
    let ended = output_before_the_longest_wait(started);
    let time = start.elapsed();
    let [output, errors] = [output, errors].map(|file| fs::read_to_string(file.path()).unwrap());
    Lasted {
        printed: Printed {
            status: ended.status.code(),
            output: without_the_time_of_the_reading(output),
            errors,
        },
        time,
    }
}

fn printed_by(command: &mut Command) -> Printed {
    printed_and_lasted(command).printed
}

fn assert_done(command: &mut Command) -> Printed {
    let printed = printed_by(command);
    assert_eq!(printed.status, Some(0), "{}", printed.errors);
    assert_eq!(printed.errors, "");
    printed
}

impl Tab {
    fn of(terminal: TestTerminal, replies: Vec<Reply>, list: Reply) -> Self {
        let session =
            Session::of_a_server_that_goes_on_after(replies, TestAgent::that_starts_a_session());
        session.computer.takes_no_work();
        session.server.answers_each_list_with(list);
        Self {
            start: Start {
                session,
                open: OpenSession::new(),
            },
            terminal,
        }
    }

    fn answered_with(replies: Vec<Reply>) -> Self {
        Self::of(TestTerminal::new(), replies, Reply::silence())
    }

    fn whose_list_is(list: &str) -> Self {
        Self::of(TestTerminal::new(), Vec::new(), Reply::of(200, list))
    }

    fn on_the_work_with(texts: &str, terminal: TestTerminal) -> Self {
        Self::of(
            terminal,
            vec![CLAIM.done_with(texts); MOST_COMMANDS_OF_A_TEST],
            Reply::of(200, &list_with(&the_work_with(texts), "")),
        )
    }

    fn on_the_work(terminal: TestTerminal) -> Self {
        Self::on_the_work_with(MOVE_IT, terminal)
    }

    fn in_the_tab(&self, mut command: Command) -> Command {
        command
            .envs(variables_of_a_hook(&self.start.open.process))
            .env(HOLDER, self.terminal.program());
        command
    }

    fn command<Word: AsRef<str>>(&self, words: &[Word]) -> Command {
        let words = words.iter().map(AsRef::as_ref);
        self.in_the_tab(command_in_the_session(
            S,
            &self.start.session.computer,
            words,
        ))
    }

    fn act(&self, act: Act) -> Command {
        self.command(&act.words())
    }

    fn hook(&self) -> Command {
        self.in_the_tab(hook_of(
            PROGRAM.as_ref(),
            &self.start.session.computer,
            &self.start.open.process,
        ))
    }

    fn the_command_and_the_hook(&self) -> [Command; 2] {
        [self.act(CLAIM), self.hook()]
    }

    fn requests(&self) -> Vec<String> {
        self.start.session.server.arrivals_since_the_last_look()
    }
}
