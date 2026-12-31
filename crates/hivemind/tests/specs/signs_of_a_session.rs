#![cfg(test)]

use std::fs::File;
use std::time::Duration;

use hivemind::accompanied_session::AccompaniedSession;
use hivemind::process::Process;
use hivemind::signs::Signs;

use crate::agent::{PRINT_THE_LIST_THAT_IS_KEPT, TestAgent};
use crate::companions::{Accompanied, OpenSession, ROOM_OF_A_BUSY_COMPUTER, quick_companion_on};
use crate::computer::{Computer, PROGRAM};
use crate::quick_watcher::seconds;
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::S;
use crate::timed_rounds::moment_at;

pub const R: &str = "3a9c51de-7b1f-4a86-9d0e-5c2b8f7e6a14";
pub const WORKING: &str = r#"{"state":"working"}"#;
pub const ASKING: &str = r#"{"state":"asking"}"#;
pub const IDLE: &str = r#"{"state":"idle"}"#;
pub const UNKNOWN: &str = r#"{"state":"unknown"}"#;
pub const GONE: &str = r#"{"state":"gone"}"#;
const SECONDS_BETWEEN_LOOKS: usize = 10;

pub struct ListedSession {
    pub session: Session,
    pub open: OpenSession,
}

pub struct SessionWithSigns {
    pub session: Session,
    pub open: Accompanied,
}

pub struct Window {
    pub open: OpenSession,
    accompanied: AccompaniedSession,
    signs: Signs,
}

pub struct TimedSigns {
    pub session: Session,
    pub window: Window,
}

pub fn sign_of(session: &str, body: &str) -> String {
    format!("PATCH /sessions/{session} {body}")
}

pub fn listed_with(rest: &str, session: &str, process: &Process) -> String {
    let number = process.number;
    format!(r#"{{"pid":{number},"sessionId":"{session}"{rest}}}"#)
}

pub fn listed(status: &str, session: &str, process: &Process) -> String {
    listed_with(&format!(r#","status":"{status}""#), session, process)
}

pub fn within(seconds_of_the_companion: u64) -> Duration {
    seconds(seconds_of_the_companion) + ROOM_OF_A_BUSY_COMPUTER
}

impl Computer {
    pub fn tells_signs(&self) {
        self.replace_in_the_settings(r#""signs":false"#, r#""signs":true"#);
    }

    pub fn tells_no_signs(&self) {
        self.replace_in_the_settings(r#""signs":true"#, r#""signs":false"#);
    }
}

impl Session {
    pub fn lists_s_with(&self, status: &str, process: &Process) {
        self.agent.keeps_as_the_list(&[listed(status, S, process)]);
    }
}

impl ListedSession {
    pub fn answered_with(replies: Vec<Reply>) -> Self {
        let agent = TestAgent::that_starts_a_session();
        agent.lists_with(PRINT_THE_LIST_THAT_IS_KEPT);
        let session = Session::of_a_server_that_goes_on_after(replies, agent);
        session.computer.takes_no_work();
        session.computer.tells_signs();
        let open = OpenSession::new();
        session.lists_s_with("idle", &open.process);
        Self { session, open }
    }

    pub fn new() -> Self {
        Self::answered_with(Vec::new())
    }

    pub fn is_listed_with(&self, status: &str) {
        self.session.lists_s_with(status, &self.open.process);
    }

    pub fn gets_a_quick_companion(self) -> SessionWithSigns {
        let mut companion = quick_companion_on(&self.session.computer, &self.open.process);
        SessionWithSigns {
            open: self.open.accompanied_by(&mut companion),
            session: self.session,
        }
    }

    pub fn timed(self) -> TimedSigns {
        TimedSigns {
            window: Window::on(&self.session.computer, self.open),
            session: self.session,
        }
    }
}

impl SessionWithSigns {
    pub fn process(&self) -> &Process {
        &self.open.session.process
    }

    pub fn is_listed_with(&self, status: &str) {
        self.session.lists_s_with(status, self.process());
    }
}

impl Window {
    pub fn on(computer: &Computer, open: OpenSession) -> Self {
        Self {
            accompanied: AccompaniedSession {
                process: open.process.clone(),
                started_by: None,
                lock_of_the_companion: File::open(PROGRAM).unwrap(),
            },
            signs: Signs::before_the_first(computer.own()),
            open,
        }
    }

    pub fn is_looked_at(&mut self, second: u64) {
        self.signs.look(&self.accompanied, &|| moment_at(second));
    }

    pub fn is_found_ended_at(&mut self, second: u64) {
        self.signs
            .tell_the_end(&self.accompanied, &|| moment_at(second));
    }
}

impl TimedSigns {
    pub fn is_listed_with(&self, status: &str) {
        self.session.lists_s_with(status, &self.window.open.process);
    }

    pub fn says_at(&mut self, second: u64) -> Vec<String> {
        self.window.is_looked_at(second);
        self.session.server.arrivals_since_the_last_look()
    }

    pub fn says_when_it_is_found_ended_at(&mut self, second: u64) -> Vec<String> {
        self.window.is_found_ended_at(second);
        self.session.server.arrivals_since_the_last_look()
    }

    pub fn says_from_to(&mut self, first: u64, last: u64) -> Vec<(u64, String)> {
        (first..=last)
            .step_by(SECONDS_BETWEEN_LOOKS)
            .flat_map(|second| {
                self.says_at(second)
                    .into_iter()
                    .map(move |said| (second, said))
            })
            .collect()
    }
}
