#![cfg(test)]

use crate::agent::TestAgent;
use crate::computer::Computer;
use crate::runs::{computer_of, ran_on, run_on, start};
use crate::server::{ASKED_FOR_A_WORK, Reply, Seen, TestServer, told_a_session_of};
use crate::work::{ANOTHER_WORK, W};

struct Taken {
    server: TestServer,
    agent: TestAgent,
    computer: Computer,
}

fn whose_step_was_not_taken_and_then(later: Vec<Reply>) -> Taken {
    let first_run = vec![Reply::with_w(), Reply::of(500, "")];
    let server = TestServer::with([first_run, later].concat());
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    assert_eq!(ran_on(&computer).status, Some(1));
    Taken {
        server,
        agent,
        computer,
    }
}

fn said_after_the_first_run(seen: &Seen) -> Vec<String> {
    seen.said().split_off(2)
}

#[test]
fn the_server_is_back() {
    let taken = whose_step_was_not_taken_and_then(vec![
        Reply::taken(),
        Reply::with_another_work(),
        Reply::taken(),
    ]);

    let ran = ran_on(&taken.computer);

    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.output, format!("{ANOTHER_WORK}\n"));
    assert_eq!(taken.agent.works_started(), [W, ANOTHER_WORK]);
    assert_eq!(
        said_after_the_first_run(&taken.server.seen()),
        [
            &told_a_session_of(W),
            ASKED_FOR_A_WORK,
            &told_a_session_of(ANOTHER_WORK)
        ]
    );
}

#[test]
fn the_server_is_still_away() {
    for reply in [Reply::of(500, ""), Reply::silence()] {
        let taken = whose_step_was_not_taken_and_then(vec![reply]);

        let ran = ran_on(&taken.computer);

        assert_eq!(ran.status, Some(1));
        assert_eq!(ran.output, "");
        assert!(ran.errors().contains("the next run tells it"));
        assert_eq!(taken.agent.works_started(), [W]);
        assert_eq!(
            said_after_the_first_run(&taken.server.seen()),
            [told_a_session_of(W)]
        );
    }
}

#[test]
fn the_work_went_to_another_computer_meanwhile() {
    let taken = whose_step_was_not_taken_and_then(vec![
        Reply::of(409, ""),
        Reply::with_another_work(),
        Reply::taken(),
    ]);

    let ran = ran_on(&taken.computer);

    assert_eq!(ran.status, Some(0));
    assert!(ran.errors().contains("does not count"));
    assert_eq!(taken.agent.works_started(), [W, ANOTHER_WORK]);
    assert_eq!(
        said_after_the_first_run(&taken.server.seen()),
        [
            &told_a_session_of(W),
            ASKED_FOR_A_WORK,
            &told_a_session_of(ANOTHER_WORK)
        ]
    );
}

#[test]
fn the_run_was_killed_before_the_server_answered_the_step() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        Reply::silence(),
        Reply::taken(),
        Reply::without_a_work(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let run = start(&mut run_on(&computer));
    assert_eq!(server.next_arrival(), ASKED_FOR_A_WORK);
    assert_eq!(server.next_arrival(), told_a_session_of(W));
    run.killed();

    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(agent.works_started(), [W]);
    assert_eq!(
        said_after_the_first_run(&server.seen()),
        [&told_a_session_of(W), ASKED_FOR_A_WORK]
    );
}
