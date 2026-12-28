#![cfg(test)]

use crate::server::{ASKED_FOR_A_WORK, told_as_completed, told_as_failed};
use crate::session::{P, Session, errors_of_a_refused};
use crate::work::W;

struct End {
    command: &'static str,
    word: &'static str,
    step: String,
}

fn completed() -> End {
    End {
        command: "complete",
        word: "completed",
        step: told_as_completed(W),
    }
}

fn failed() -> End {
    End {
        command: "fail",
        word: "failed",
        step: told_as_failed(W),
    }
}

fn assert_that_nothing_else_is_told_after(end: &End, later: &[&str]) {
    for status_of_the_end in [204, 500] {
        let session = Session::answered(&[status_of_the_end]);
        session.ends_with(end.command);
        assert_eq!(
            session.server.arrivals_since_the_last_look(),
            [end.step.as_str()]
        );

        let errors = errors_of_a_refused(&session.runs(later));

        let how_it_ended = format!("The work {W} ended as {}", end.word);
        assert!(errors.contains(&how_it_ended), "{errors}");
        assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
        session.takes_work();
        for request in session.server.arrivals_since_the_last_look() {
            assert!([ASKED_FOR_A_WORK, &end.step].contains(&request.as_str()));
        }
    }
}

#[test]
fn a_second_end_of_another_kind() {
    assert_that_nothing_else_is_told_after(&completed(), &["fail", W]);
    assert_that_nothing_else_is_told_after(&failed(), &["complete", W]);
}

#[test]
fn a_pull_request_after_the_end() {
    for end in [completed(), failed()] {
        assert_that_nothing_else_is_told_after(&end, &["link", W, P]);
    }
}
