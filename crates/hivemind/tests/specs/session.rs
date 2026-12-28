#![cfg(test)]

use std::net::TcpListener;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::runs::{Ran, computer_at, ran_on, ran_with, work_command_on};
use crate::server::{Reply, TestServer, told_a_pull_request_of, told_as_completed, told_as_failed};
use crate::work::W;

pub const P: &str = "https://code.example/ada/engine/pull/12";
pub const ANOTHER_ADDRESS: &str = "https://code.example/ada/notes/pull/12";
pub const TELLS_LATER: [&str; 3] = [
    "is kept",
    "The next command for this work or the next run of hivemind work take tells it",
    "need not be run again",
];

pub struct Session {
    pub server: TestServer,
    pub agent: TestAgent,
    pub computer: Computer,
}

pub fn each_command_with_its_step() -> [(Vec<&'static str>, String); 3] {
    [
        (vec!["link", W, P], told_a_pull_request_of(W, P)),
        (vec!["complete", W], told_as_completed(W)),
        (vec!["fail", W], told_as_failed(W)),
    ]
}

pub fn answered_with(statuses: &[u16]) -> Vec<Reply> {
    statuses
        .iter()
        .map(|status| Reply::of(*status, ""))
        .collect()
}

impl Session {
    pub fn on(server: TestServer) -> Self {
        let agent = TestAgent::that_starts_a_session();
        let computer = computer_at(&server.address(), &agent);
        computer.told_the_start_of(W, State::Started);
        Self {
            server,
            agent,
            computer,
        }
    }

    pub fn with(replies: Vec<Reply>) -> Self {
        Self::on(TestServer::with(replies))
    }

    pub fn answered(statuses: &[u16]) -> Self {
        Self::with(answered_with(statuses))
    }

    pub fn that_reaches_no_server() -> Self {
        let session = Self::with(Vec::new());
        let closed = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        session
            .computer
            .replace_in_the_settings(&session.server.address(), &format!("http://{closed}"));
        session
    }

    pub fn runs(&self, words: &[&str]) -> Ran {
        ran_with(&mut work_command_on(&self.computer, words))
    }

    pub fn links(&self, address: &str) -> Ran {
        self.runs(&["link", W, address])
    }

    pub fn ends_with(&self, command: &str) -> Ran {
        self.runs(&[command, W])
    }

    pub fn takes_work(&self) -> Ran {
        ran_on(&self.computer)
    }

    pub fn said(self) -> Vec<String> {
        self.server.seen().said()
    }
}

pub fn assert_taken(ran: &Ran) {
    assert_eq!(ran.errors(), "");
    assert_eq!(ran.output, "");
    assert_eq!(ran.status, Some(0));
}

pub fn errors_of_a_refused(ran: &Ran) -> String {
    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{errors}");
    assert_eq!(ran.output, "", "{errors}");
    errors
}

pub fn assert_told_before(ran: &Ran) {
    let errors = ran.errors();
    assert_eq!(ran.status, Some(0), "{errors}");
    assert_eq!(ran.output, "", "{errors}");
    assert!(errors.contains("was told before"), "{errors}");
}

pub fn assert_kept_for_later(ran: &Ran) {
    let errors = errors_of_a_refused(ran);
    for words in TELLS_LATER {
        assert!(errors.contains(words), "{errors}");
    }
}
