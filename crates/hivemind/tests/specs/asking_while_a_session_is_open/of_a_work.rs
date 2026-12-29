#![cfg(test)]

use std::fs;
use std::thread;
use std::time::Duration;

use hivemind::process::Process;
use hivemind::record::State;
use hivemind::requests::SessionStep;

use crate::agent::TestAgent;
use crate::companions::{
    Accompanied, OpenSession, companion_on, quick_companion_on, within_a_pause_of,
};
use crate::computer::PROGRAM;
use crate::hook_of_claude_code::{ATTENDED, PROCESS};
use crate::processes::{LONGEST_WAIT, is_running, processes_with_the_file, wait_until};
use crate::quick_watcher::{heartbeats_in, said_in, seconds};
use crate::server::{Reply, told_a_session_of, told_as_completed};
use crate::session::{Session, assert_taken};
use crate::work::{ANOTHER_WORK, W};

const TIME_FOR_A_ROUND: Duration = Duration::from_secs(5);

fn agent_whose_session_gets_a_companion() -> TestAgent {
    TestAgent::that_runs(&format!(
        r#"leave_a_session
read -r id process < "$here/sessions"
{PROCESS}="$process" {ATTENDED}=1 '{PROGRAM}' hook run"#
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
    let mut companion = companion_on(&session.computer, &of_a_work.process);

    let mut open = of_a_work.accompanied_by(&mut companion);

    open.wait_for_the_end_of_the_companion(LONGEST_WAIT);
    assert!(is_running(&open.session.number()));
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
}

#[test]
fn the_record_of_its_own_session_cannot_be_read_for_a_time() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let of_a_work = OpenSession::new();
    computer.holds_a_session_of(W, of_a_work.process.clone());
    let record = computer.record_file(W);
    let aside = computer.home().join("aside");
    fs::rename(&record, &aside).unwrap();
    fs::write(&record, "{").unwrap();
    session.server.gets(Reply::with_another_work());
    let mut companion = quick_companion_on(computer, &of_a_work.process);
    let mut open = of_a_work.accompanied_by(&mut companion);
    let time_of_two_rounds = seconds(50);
    let meanwhile = session.server.arrivals_within(time_of_two_rounds);
    assert_eq!(said_in(&meanwhile), [""; 0]);
    assert!(open.has_its_companion());
    let met = computer.text_of_the_last_round();
    assert!(met.contains(record.to_str().unwrap()), "{met}");

    fs::rename(aside, record).unwrap();

    open.wait_for_the_end_of_the_companion(within_a_pause_of(30).end);
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    assert_eq!(session.agent.works_started(), [""; 0]);
}

#[test]
fn the_record_of_its_own_session_can_be_read_again_while_a_round_waits_for_its_turn() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::taken_after(Duration::from_secs(8))],
        TestAgent::that_starts_a_session(),
    );
    let computer = &session.computer;
    let of_a_work = OpenSession::new();
    computer.holds_a_session_of(W, of_a_work.process.clone());
    computer.told_the_start_of(ANOTHER_WORK, State::Started);
    let record = computer.record_file(W);
    let aside = computer.home().join("aside");
    fs::rename(&record, &aside).unwrap();
    fs::write(&record, "{").unwrap();
    let command = session.starts(&["complete", ANOTHER_WORK]);
    assert_eq!(
        session.server.next_arrival(),
        told_as_completed(ANOTHER_WORK)
    );
    let mut companion = companion_on(computer, &of_a_work.process);
    let mut open = of_a_work.accompanied_by(&mut companion);
    wait_until("the lock of the run", || {
        computer.own().holds_a_lock("lock").unwrap()
    });
    let time_for_the_first_reading = Duration::from_secs(1);
    thread::sleep(time_for_the_first_reading);

    fs::rename(aside, record).unwrap();

    open.wait_for_the_end_of_the_companion(Duration::from_secs(12));
    assert_taken(&command.ended());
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
    let process = session.agent.process_of_the_session().parse().unwrap();
    let lock = computer.lock_of_the_companion_of(&Process::with_the_number(process).unwrap());
    let companion = processes_with_the_file(&lock).concat();
    assert!(is_running(&companion));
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
