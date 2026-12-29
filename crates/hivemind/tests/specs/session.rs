#![cfg(test)]

use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::processes::sockets_of;
use crate::runs::{Ran, Started, computer_of, ran_on, start, work_command_on};
use crate::server::{
    Replies, Reply, TestServer, told_a_pull_request_of, told_as_completed, told_as_failed,
};
use crate::work::W;

pub const P: &str = "https://code.example/ada/engine/pull/12";
pub const ANOTHER_ADDRESS: &str = "https://code.example/ada/notes/pull/12";
pub const TELLS_LATER: [&str; 3] = [
    "is kept",
    "hivemind tells it later",
    "need not be run again",
];
pub const STEPS_IN_70_SECONDS: usize = 14;
const TIME_FOR_A_REQUEST: Duration = Duration::from_secs(2);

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
    pub fn not_started_yet_with(replies: Vec<Reply>) -> Self {
        Self::not_started_yet_and_answered_with(Replies {
            to_heartbeats: Vec::new(),
            to_others: replies,
        })
    }

    pub fn not_started_yet_and_answered_with(replies: Replies) -> Self {
        let server = TestServer::that_answers(replies);
        let agent = TestAgent::that_starts_a_session();
        let computer = computer_of(&server, &agent);
        Self {
            server,
            agent,
            computer,
        }
    }

    pub fn with(replies: Vec<Reply>) -> Self {
        let session = Self::not_started_yet_with(replies);
        session.computer.told_the_start_of(W, State::Started);
        session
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

    pub fn starts(&self, words: &[&str]) -> Started {
        start(&mut work_command_on(&self.computer, words))
    }

    pub fn starts_to_take_work(&self) -> Started {
        self.starts(&["take"])
    }

    pub fn runs(&self, words: &[&str]) -> Ran {
        self.starts(words).ended()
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

pub fn replies_over_70_seconds() -> Vec<Reply> {
    vec![Reply::taken_after(Duration::from_secs(5)); STEPS_IN_70_SECONDS]
}

pub fn assert_waits_without_a_socket(started: &mut Started) {
    thread::sleep(TIME_FOR_A_REQUEST);

    let sockets = sockets_of(started.process());

    assert!(started.still_runs());
    assert_eq!(sockets, "");
}

pub fn assert_given_up_after_60_seconds(ran: &Ran) {
    let limits = Duration::from_secs(60)..Duration::from_secs(63);
    assert!(limits.contains(&ran.lasted), "{:?}", ran.lasted);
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
