#![cfg(test)]

use std::time::Duration;

use hivemind::record::State;
use hivemind::requests::SessionStep;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, companion_on};
use crate::computer::PROGRAM;
use crate::processes::{LONGEST_WAIT, is_running, wait_until};
use crate::quick_watcher::heartbeats_in;
use crate::server::{Reply, told_a_session_of};
use crate::session::{Session, assert_taken};
use crate::work::{ANOTHER_WORK, W};

const TIME_FOR_A_ROUND: Duration = Duration::from_secs(5);

fn agent_whose_session_gets_a_companion() -> TestAgent {
    TestAgent::that_runs(&format!(
        r#"leave_a_session
read -r id process < "$here/sessions"
'{PROGRAM}' session accompany "$process" > /dev/null 2>&1 &
echo $! | tell companion"#
    ))
}

#[test]
fn the_companion_of_the_session_of_a_work_ends_while_the_taking_is_off() {
    let session = Session::that_waits_for_a_work();
    let of_a_work = OpenSession::new();
    session
        .computer
        .holds_a_session_of(W, of_a_work.process.clone());
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    let mut companion = companion_on(&session.computer, &of_a_work.number());

    let mut open = of_a_work.accompanied_by(&mut companion);

    open.wait_for_the_end_of_the_companion(LONGEST_WAIT);
    assert!(is_running(&open.session.number()));
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
}

#[test]
fn an_agent_that_opens_its_session_at_a_terminal() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w()],
        agent_whose_session_gets_a_companion(),
    );
    let computer = &session.computer;
    let mut of_a_person = Accompanied::on(computer);
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    let companion = session.agent.process("companion");
    of_a_person.session.is_killed();
    of_a_person.loses_its_companion();
    assert_taken(&session.ends_with("complete"));
    session.server.arrivals_since_the_last_look();

    computer.told_the_start_of(ANOTHER_WORK, State::Started);
    computer.change_the_record_of(ANOTHER_WORK, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
    });
    session.server.gets(Reply::with_a_third_work());

    wait_until("the end of the companion of the session of W", || {
        !is_running(&companion)
    });
    let arrivals = session.server.arrivals_within(TIME_FOR_A_ROUND);
    assert_eq!(
        heartbeats_in(&arrivals).len(),
        arrivals.len(),
        "{arrivals:#?}"
    );
    assert!(is_running(&session.agent.process_of_the_session()));
    assert_eq!(session.agent.works_started(), [W]);
}
