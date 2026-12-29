#![cfg(test)]

use std::time::{Duration, Instant};

use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_in, seconds};
use crate::server::{ASKED_FOR_A_WORK, Reply, told_a_session_of};
use crate::session::Session;
use crate::work::W;

const AN_HOUR: i64 = 3_600;

#[test]
fn a_server_that_says_nothing_of_the_pause() {
    let session = Session::that_waits_for_a_work();

    let _open = Accompanied::on(&session.computer);

    let [first, second] = [(); 2].map(|()| {
        session
            .server
            .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT)
    });
    let gone = second[0].at - first[0].at;
    let limits = Duration::from_secs(30)..Duration::from_secs(43);
    assert!(limits.contains(&gone), "{gone:?}");
}

#[test]
fn a_round_that_lasts() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::with_w()],
        TestAgent::that_starts_a_session_after("sleep 8"),
    );
    session.computer.allows_at_work(2);

    let _open = Accompanied::quickly_on(&session.computer);

    let step = told_a_session_of(W);
    let round = session.server.arrivals_until(&step, LONGEST_WAIT);
    let next = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    let lasted = round[1].at - round[0].at;
    assert!(lasted >= Duration::from_secs(8), "{lasted:?}");
    let gone = next[0].at - round[1].at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}

#[test]
fn the_time_of_the_day_moves_by_an_hour() {
    for seconds_of_the_move in [AN_HOUR, -AN_HOUR] {
        let session = Session::that_waits_for_a_work();
        let _open = Accompanied::quickly_on(&session.computer);
        session
            .server
            .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
        session.computer.waits_for_the_end_of_the_round();

        let moved = Instant::now();
        session
            .computer
            .moves_the_time_of_the_day_by(seconds_of_the_move);

        let before_the_round_after_the_next = seconds(29);
        let arrivals = session
            .server
            .arrivals_within(before_the_round_after_the_next);
        assert_eq!(
            said_in(&arrivals),
            [ASKED_FOR_A_WORK],
            "{seconds_of_the_move}"
        );
        let gone = arrivals[0].at - moved;
        assert!(within_a_pause_of(0).contains(&gone), "{gone:?}");
    }
}
