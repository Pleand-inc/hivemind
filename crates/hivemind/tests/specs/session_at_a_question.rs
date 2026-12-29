#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::kept_questions::QuestionsOfAWork;
use tempfile::TempDir;

use crate::agent::TestAgent;
use crate::companions::{OpenSession, ROOM_OF_A_BUSY_COMPUTER};
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::PROCESS;
use crate::processes::LONGEST_WAIT;
use crate::runs::{Ran, Started, in_the_environment_of_a_test, start_with};
use crate::server::{
    Arrival, Replies, Reply, Then, answer, asked_for_the_answer_to, told_the_end_of_the_question,
};
use crate::session::Session;
use crate::work::{W, w};

pub const PROMPT: &str = "1f08d2b0-dd39-41b1-8a15-83abff2e3e87";
pub const INPUT: &str = r#"{"command":"uname -s","description":"Print the kernel name"}"#;
pub const ALLOWS: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
pub const DENIES: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"The person who handed the work over denied this on the web."}}}"#;
pub const LONGER_THAN_SOME_REQUESTS: Duration = Duration::from_secs(5);
pub const LONGEST_TIME_TO_AN_END: Duration = Duration::from_secs(5);
const LONGEST_TIME_TO_THE_END_OF_A_HOOK: Duration = Duration::from_secs(3);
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

fn event_of_the_call(id: &str, name: &str, asked: &str) -> String {
    asked.replace("PermissionRequest", name).replacen(
        '{',
        &format!(r#"{{"tool_use_id":"{id}","#),
        1,
    )
}

pub fn event_of_a_call(name: &str, asked: &str) -> String {
    event_of_the_call("toolu_01", name, asked)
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

    pub fn call_ran_in(&self, work: &str, event_of_the_call: &str) -> Ran {
        start_with(
            event_of_the_call,
            &mut self.hook_that_runs(["settle", work]),
        )
        .ended()
    }

    pub fn call_ran(&self, event_of_the_call: &str) -> Ran {
        self.call_ran_in(W, event_of_the_call)
    }

    pub fn equal_call_ran(&self, id: &str) {
        assert_ended_with(
            "",
            &self.call_ran(&event_of_the_call(id, "PostToolUse", &event())),
        );
    }

    pub fn next_end_within(&self, longest: Duration) -> Arrival {
        self.session
            .server
            .arrivals_until_the_end_of_a_question(longest)
            .pop()
            .unwrap()
    }

    pub fn end_arrives_soon(&self, question: &str, answer: &str) {
        self.session.server.arrivals_until(
            &told_the_end_of_the_question(question, answer),
            LONGEST_TIME_TO_AN_END + ROOM_OF_A_BUSY_COMPUTER,
        );
    }

    pub fn ends_within(&self, time: Duration) -> Vec<String> {
        self.session
            .server
            .arrivals_within(time)
            .into_iter()
            .filter(Arrival::tells_the_end_of_a_question)
            .map(|arrival| arrival.said)
            .collect()
    }

    pub fn two_that_ended_at_the_same_moment(&self) -> [String; 2] {
        let hooks = [self.asks(), self.asks()];
        let questions = [self.told_question(), self.told_question()];
        for hook in hooks {
            hook.killed();
        }
        questions
    }

    pub fn file_of(&self, question: &str) -> PathBuf {
        self.session
            .computer
            .folder()
            .join("questions")
            .join(W)
            .join(format!("{question}.json"))
    }

    pub fn cannot_write_the_file_of(&self, question: &str) {
        fs::create_dir(self.file_of(question).with_extension("json.new")).unwrap();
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

pub fn assert_that_it_ends_soon_without_a_decision(hook: Started) {
    let since = Instant::now();

    let ran = hook.ended();

    let lasted = since.elapsed();
    assert!(
        lasted < LONGEST_TIME_TO_THE_END_OF_A_HOOK + ROOM_OF_A_BUSY_COMPUTER,
        "{lasted:?}"
    );
    assert_ended_with("", &ran);
}

pub fn assert_that_they_run_5_seconds_later<const COUNT: usize>(hooks: [&mut Started; COUNT]) {
    thread::sleep(Duration::from_secs(5));
    assert_eq!(hooks.map(Started::still_runs), [true; COUNT]);
}

pub fn assert_that_it_waits_and_printed_nothing(mut hook: Started) {
    assert!(hook.still_runs());
    let ran = hook.ended_by_the_signal_15();
    assert_eq!(ran.output, "");
    assert_eq!(ran.errors(), "");
}
