#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use hivemind::record::State;
use tempfile::TempDir;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::computer::Computer;
use crate::processes::end_what_is_left_of;
use crate::runs::{Started, computer_of, run_on, start, work_command_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, told_a_pull_request_of};
use crate::session::P;
use crate::session_on_the_record::{NAME, S, START, command_in_the_session};
use crate::work::W;

const AT_ONCE: Duration = Duration::from_secs(2);

struct Beside {
    server: TestServer,
    agent: TestAgent,
    computer: Computer,
    around: TempDir,
}

fn start_of_the_work() -> String {
    format!(r#"POST /works/{NAME}/start {{"session":"{S}","what":"Move the button to the left"}}"#)
}

impl Beside {
    fn with(agent: TestAgent, replies: impl Fn(PathBuf) -> Vec<Reply>) -> Self {
        let around = TempDir::new().unwrap();
        let server = TestServer::with(replies(around.path().join("answers")));
        let computer = computer_of(&server, &agent);
        computer.told_the_start_of(W, State::Started);
        Self {
            server,
            agent,
            computer,
            around,
        }
    }

    fn whose_first_answer_waits(second: &Reply) -> Self {
        Self::with(TestAgent::that_starts_a_session(), |answers| {
            vec![Reply::taken_once_there_is(answers), second.clone()]
        })
    }

    fn lets_the_first_answer_go(&self) {
        fs::write(self.around.path().join("answers"), "").unwrap();
    }

    fn starts_the_work(&self) -> Started {
        start(&mut command_in_the_session(
            S,
            &self.computer,
            START.words(),
        ))
    }

    fn takes_work(&self) -> Started {
        start(&mut run_on(&self.computer))
    }

    fn links(&self) -> Started {
        start(&mut work_command_on(&self.computer, &["link", W, P]))
    }

    fn assert_sent_at_once(&self, said: &str, begin: impl Fn(&Self) -> Started) {
        let start = Instant::now();
        let started = begin(self);
        let arrival = self.server.next();
        assert_eq!(arrival.said, said);
        let gone = arrival.at - start;
        assert!(gone < AT_ONCE, "{gone:?}");
        assert_eq!(started.ended().status, Some(0));
    }
}

#[test]
fn a_run_is_at_work() {
    let beside = Beside::with(TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT), |_| {
        vec![Reply::with_another_work(), START.done()]
    });
    let run = beside.takes_work();
    assert_eq!(beside.server.next_arrival(), ASKED_FOR_A_WORK);
    let agent = beside.agent.process("process");

    beside.assert_sent_at_once(&start_of_the_work(), Beside::starts_the_work);

    run.killed();
    end_what_is_left_of(&[agent]);
}

#[test]
fn a_command_that_tells_a_step_is_at_work() {
    let beside = Beside::whose_first_answer_waits(&START.done());
    let mut link = beside.links();
    assert_eq!(beside.server.next_arrival(), told_a_pull_request_of(W, P));

    beside.assert_sent_at_once(&start_of_the_work(), Beside::starts_the_work);

    assert!(link.still_runs());
    beside.lets_the_first_answer_go();
    assert_eq!(link.ended().status, Some(0));
}

fn assert_sent_beside_a_start_of_a_work(
    said: &str,
    begin: impl Fn(&Beside) -> Started,
    reply: &Reply,
) {
    let beside = Beside::whose_first_answer_waits(reply);
    let mut first = beside.starts_the_work();
    assert_eq!(beside.server.next_arrival(), start_of_the_work());

    beside.assert_sent_at_once(said, begin);

    assert!(first.still_runs());
    beside.lets_the_first_answer_go();
    first.ended();
}

#[test]
fn another_command_of_the_record_is_at_work() {
    assert_sent_beside_a_start_of_a_work(
        &start_of_the_work(),
        Beside::starts_the_work,
        &START.done(),
    );
}

#[test]
fn a_command_of_this_spec_is_at_work() {
    assert_sent_beside_a_start_of_a_work(
        ASKED_FOR_A_WORK,
        Beside::takes_work,
        &Reply::without_a_work(),
    );
    assert_sent_beside_a_start_of_a_work(
        &told_a_pull_request_of(W, P),
        Beside::links,
        &Reply::taken(),
    );
}
