#![cfg(test)]

use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::Accompanied;
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::settings_with_the_hook_of;
use crate::processes::{LONGEST_WAIT, is_running, wait_until};
use crate::quick_watcher::said_in;
use crate::server::{Reply, heartbeat_of, told_a_session_of, told_as_completed};
use crate::session::{Session, assert_taken};
use crate::work::W;

const END_OF_A_COMPANION: Duration = Duration::from_secs(12);
const TIME_OF_A_HEARTBEAT: Duration = Duration::from_secs(75);

fn assert_that_two_companions_end_while_the_settings_are(text: &str, status: i32) {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    computer.allows_at_work(2);
    session.server.gets(Reply::with_w());
    let mut two = [(); 2].map(|()| Accompanied::on(computer));
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    computer.waits_for_the_end_of_the_round();
    computer.keeps_as_settings_of_claude_code(text);

    let ran = computer.runs_the_hook_command("remove");

    assert_eq!(ran.status, Some(status), "{text}: {}", ran.errors());
    for open in &mut two {
        open.wait_for_the_end_of_the_companion(END_OF_A_COMPANION);
    }
    let heartbeat = heartbeat_of(W);
    for _ in 0..2 {
        let arrivals = session
            .server
            .arrivals_until(&heartbeat, TIME_OF_A_HEARTBEAT);
        assert_eq!(said_in(&arrivals), [&heartbeat], "{text}");
    }
    assert!(is_running(&session.agent.process_of_the_session()));
    for open in &two {
        assert!(is_running(&open.session.number()), "{text}");
    }
}

#[test]
fn two_sessions_are_open() {
    thread::scope(|scope| {
        for (text, status) in [
            (settings_with_the_hook_of(PROGRAM), 0),
            ("{}".to_owned(), 0),
            ("[]".to_owned(), 1),
        ] {
            scope.spawn(move || {
                assert_that_two_companions_end_while_the_settings_are(&text, status);
            });
        }
    });
}

#[test]
fn a_round_waits_for_its_turn() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::taken_after(Duration::from_secs(8))],
        TestAgent::that_starts_a_session(),
    );
    session.computer.told_the_start_of(W, State::Started);
    let command = session.starts(&["complete", W]);
    assert_eq!(session.server.next_arrival(), told_as_completed(W));
    let mut open = Accompanied::on(&session.computer);
    wait_until("the lock of the run", || {
        session.computer.own().holds_a_lock("lock").unwrap()
    });

    let ran = session.computer.runs_the_hook_command("remove");

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    open.wait_for_the_end_of_the_companion(LONGEST_WAIT);
    assert_taken(&command.ended());
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    assert!(is_running(&open.session.number()));
}
