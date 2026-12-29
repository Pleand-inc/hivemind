#![cfg(test)]

use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::kept_questions::QuestionsOfAWork;
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::companions::OpenSession;
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::PROCESS;
use crate::processes::LONGEST_WAIT;
use crate::runs::{Ran, Started, in_the_environment_of_a_test, start_with};
use crate::server::{Arrival, Replies, Reply, Then, answer, asked_for_the_answer_to};
use crate::session::Session;
use crate::work::{W, w};

pub const PROMPT: &str = "1f08d2b0-dd39-41b1-8a15-83abff2e3e87";
pub const INPUT: &str = r#"{"command":"uname -s","description":"Print the kernel name"}"#;
pub const ALLOWS: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
pub const DENIES: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"The person who handed the work over denied this on the web."}}}"#;
pub const LONGER_THAN_SOME_REQUESTS: Duration = Duration::from_secs(5);
const TIME_FOR_A_REQUEST_ON_ITS_WAY: Duration = Duration::from_secs(2);

pub struct SessionAtAQuestion {
    pub session: Session,
    pub open: OpenSession,
    pub temporary: TempDir,
}

pub fn event_with(tool: &str, input: &str) -> String {
    format!(
        r#"{{"session_id":"7c5dcf5d-0000-4000-8000-000000000000","cwd":"/srv/projects","prompt_id":"{PROMPT}","hook_event_name":"PermissionRequest","tool_name":"{tool}","tool_input":{input}}}"#
    )
}

pub fn event() -> String {
    event_with("Bash", INPUT)
}

pub fn event_of_a_call(name: &str, asked: &str) -> String {
    asked
        .replace("PermissionRequest", name)
        .replacen('{', r#"{"tool_use_id":"toolu_01","#, 1)
}

pub fn question_in(said: &str) -> String {
    let (_, after) = said.split_once(r#""question":""#).unwrap();
    after.split_once('"').unwrap().0.to_owned()
}

pub fn body_with_the_identifier_alone(question: &str) -> String {
    format!(r#"POST /works/{W}/questions {{"question":"{question}"}}"#)
}

pub fn answered_after(pause: Duration, decision: &str) -> Reply {
    Reply {
        at_once: Vec::new(),
        then: Then::After(pause, answer(200, &format!(r#"{{"answer":"{decision}"}}"#))),
    }
}

pub fn input_of(bytes: usize) -> String {
    let around = r#"{"command":""}"#.len();
    format!(r#"{{"command":"{}"}}"#, "a".repeat(bytes - around))
}

impl SessionAtAQuestion {
    pub fn of(session: Session) -> Self {
        let open = OpenSession::new();
        session.computer.holds_a_session_of(W, open.process.clone());
        session
            .computer
            .replace_in_the_settings(r#""take":true"#, r#""take":true,"answers":true"#);
        Self {
            session,
            open,
            temporary: TempDir::new().unwrap(),
        }
    }

    pub fn answered_with(replies: impl Into<Replies>) -> Self {
        Self::of(Session::of_a_server_that_goes_on_after(
            replies,
            TestAgent::that_starts_a_session(),
        ))
    }

    pub fn new() -> Self {
        Self::answered_with(Replies::default())
    }

    pub fn whose_question_was_taken_before(replies: Vec<Reply>) -> Self {
        let taken = vec![Reply::that_has_the_question()];
        Self::answered_with([taken, replies].concat())
    }

    pub fn turns_the_answers_off(&self) {
        self.session
            .computer
            .replace_in_the_settings(r#""answers":true"#, r#""answers":false"#);
    }

    pub fn turns_the_answers_on(&self) {
        self.session
            .computer
            .replace_in_the_settings(r#""answers":false"#, r#""answers":true"#);
    }

    pub fn hook_that_runs(&self, words: [&str; 2]) -> Command {
        let mut command = Command::new(PROGRAM);
        command.arg("question").args(words);
        let mut command = in_the_environment_of_a_test(&self.session.computer, command);
        command
            .env(PROCESS, self.open.number())
            .env("TMPDIR", self.temporary.path());
        command
    }

    pub fn asks_for(&self, event: &str) -> Started {
        start_with(event, &mut self.hook_that_runs(["ask", W]))
    }

    pub fn asks(&self) -> Started {
        self.asks_for(&event())
    }

    pub fn next_telling(&self) -> String {
        let since = Instant::now();
        while since.elapsed() < LONGEST_WAIT {
            let arrival = self.session.server.next();
            if arrival.tells_a_question() {
                return arrival.said;
            }
        }
        panic!("No question was told within {LONGEST_WAIT:?}");
    }

    pub fn told_question(&self) -> String {
        question_in(&self.next_telling())
    }

    pub fn next_request_for_the_answer_to(&self, question: &str) -> Arrival {
        self.session
            .server
            .arrivals_until(&asked_for_the_answer_to(question), LONGEST_WAIT)
            .pop()
            .unwrap()
    }

    pub fn first_request_for_an_answer(&self) -> String {
        let question = self.told_question();
        self.next_request_for_the_answer_to(&question);
        question
    }

    pub fn call_ran(&self, event_of_the_call: &str) -> Ran {
        start_with(event_of_the_call, &mut self.hook_that_runs(["settle", W])).ended()
    }

    pub fn lets_the_request_on_its_way_arrive(&self) {
        thread::sleep(TIME_FOR_A_REQUEST_ON_ITS_WAY);
        self.session.server.arrivals_since_the_last_look();
    }

    pub fn requests_within(&self, time: Duration) -> Vec<String> {
        self.session
            .server
            .arrivals_within(time)
            .into_iter()
            .map(|arrival| arrival.said)
            .collect()
    }

    pub fn questions(&self) -> QuestionsOfAWork {
        QuestionsOfAWork::on_this_computer(&self.session.computer.own(), &w())
    }
}

pub fn assert_ended_with(output: &str, ran: &Ran) {
    assert_eq!(ran.errors(), "");
    assert_eq!(ran.output, output);
    assert_eq!(ran.status, Some(0));
}

pub fn assert_that_it_waits_and_printed_nothing(mut hook: Started) {
    assert!(hook.still_runs());
    let ran = hook.ended_by_the_signal_15();
    assert_eq!(ran.output, "");
    assert_eq!(ran.errors(), "");
}
