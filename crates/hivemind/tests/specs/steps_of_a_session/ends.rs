#![cfg(test)]

use crate::session::{
    P, Session, assert_kept_for_later, assert_taken, each_command_with_its_step,
    errors_of_a_refused,
};
use crate::work::W;

#[test]
fn the_server_took_the_step() {
    for (command, step) in each_command_with_its_step() {
        let session = Session::answered(&[204]);

        assert_taken(&session.runs(&command));

        assert_eq!(session.said(), [step]);
    }
}

#[test]
fn the_server_did_not_take_the_step() {
    for (session, cause) in [
        (Session::answered(&[500]), "the status 500"),
        (Session::answered(&[401]), "the status 401"),
        (Session::that_reaches_no_server(), "gave no answer"),
    ] {
        let ran = session.links(P);

        assert_kept_for_later(&ran);
        assert!(ran.errors().contains(W), "{}", ran.errors());
        assert!(ran.errors().contains(cause), "{}", ran.errors());
    }
}

#[test]
fn the_server_does_not_count_the_work_as_one_of_this_computer() {
    for status in [409, 404] {
        let errors = errors_of_a_refused(&Session::answered(&[status]).ends_with("complete"));

        assert!(
            errors.contains(&format!(
                "The server does not count {W} as a work of this computer"
            )),
            "{errors}"
        );
        assert!(!errors.contains("tells it"), "{errors}");
    }
}
