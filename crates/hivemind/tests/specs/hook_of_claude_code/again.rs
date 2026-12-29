#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::companions::{OpenSession, hook_on};
use crate::hook_of_claude_code::{assert_done, companions_of, one_companion_of};
use crate::processes::{is_running, wait_until};
use crate::runs::ran_with;
use crate::session::Session;

const LONGER_THAN_TWO_LOOKS: Duration = Duration::from_secs(30);

#[test]
fn the_hook_is_put_in_again() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let from_before = OpenSession::new();
    assert_done(&computer.runs_the_hook_command("add"));
    assert_done(&ran_with(&mut hook_on(computer, &from_before.process)));
    let ended = one_companion_of(&from_before, computer);
    assert_done(&computer.runs_the_hook_command("remove"));
    wait_until("the end of the companion", || !is_running(&ended));
    assert_done(&computer.runs_the_hook_command("add"));

    let both = [from_before, OpenSession::new()];
    let companions = both.each_ref().map(|open| {
        assert_done(&ran_with(&mut hook_on(computer, &open.process)));
        one_companion_of(open, computer)
    });

    thread::sleep(LONGER_THAN_TWO_LOOKS);
    for (open, companion) in both.iter().zip(companions) {
        assert_eq!(companions_of(open, computer), [companion]);
    }
}
