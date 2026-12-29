#![cfg(test)]

use hivemind_rules::is_the_process;

#[test]
fn a_process_is_the_same_when_one_runs_that_began_at_the_same_moment() {
    assert!(is_the_process(true, 7, 7));
    assert!(!is_the_process(true, 7, 8));
    assert!(!is_the_process(false, 7, 7));
}
