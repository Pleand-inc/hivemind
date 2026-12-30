#![cfg(test)]

use crate::session_on_the_record::S;
use crate::signs_of_a_session::{IDLE, ListedSession, sign_of};

#[test]
fn a_session_that_stays_as_it_is() {
    let mut signs = ListedSession::new().timed();

    let said = signs.says_from_to(0, 700);

    assert_eq!(said, [0, 300, 600].map(|second| (second, sign_of(S, IDLE))));
}

#[test]
fn the_computer_slept() {
    const BEFORE: u64 = 10_000;
    for after in [BEFORE + 3_600, BEFORE - 3_600] {
        let mut signs = ListedSession::new().timed();
        assert_eq!(signs.says_at(BEFORE), [sign_of(S, IDLE)]);

        assert_eq!(signs.says_at(after), [sign_of(S, IDLE)], "{after}");
        assert_eq!(signs.says_at(after + 10), [""; 0], "{after}");
    }
}
