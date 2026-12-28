#![cfg(test)]

use std::fs;
use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::processes::sockets_of;
use crate::runs::{start, work_command_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, told_a_pull_request_of};
use crate::session::{ANOTHER_ADDRESS, P, Session, assert_taken};
use crate::work::{ANOTHER_WORK, W};

const TIME_FOR_A_REQUEST: Duration = Duration::from_secs(2);

#[test]
fn two_sessions_at_once() {
    for work_of_the_second in [W, ANOTHER_WORK] {
        let around = tempfile::tempdir().unwrap();
        let answers = around.path().join("answers");
        let session = Session::with(vec![
            Reply::taken_once_there_is(answers.clone()),
            Reply::taken(),
            Reply::without_a_work(),
        ]);
        session
            .computer
            .told_the_start_of(ANOTHER_WORK, State::Started);
        let mut first = start(&mut work_command_on(&session.computer, &["link", W, P]));
        assert_eq!(session.server.next_arrival(), told_a_pull_request_of(W, P));
        let mut second = start(&mut work_command_on(
            &session.computer,
            &["link", work_of_the_second, ANOTHER_ADDRESS],
        ));
        thread::sleep(TIME_FOR_A_REQUEST);

        let sockets_while_the_first_is_at_work = sockets_of(second.process());

        assert!(first.still_runs());
        assert!(second.still_runs());
        assert_eq!(sockets_while_the_first_is_at_work, "");
        fs::write(answers, "").unwrap();
        assert_taken(&first.ended());
        assert_taken(&second.ended());
        session.takes_work();
        assert_eq!(
            session.said(),
            [
                &told_a_pull_request_of(W, P),
                &told_a_pull_request_of(work_of_the_second, ANOTHER_ADDRESS),
                ASKED_FOR_A_WORK
            ]
        );
    }
}
