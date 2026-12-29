#![cfg(test)]

use std::time::Duration;

use hivemind::hold::Hold;
use hivemind::moment::Moment;

use crate::agent::TestAgent;
use crate::runs::{computer_of, ran_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, Then, answer, told_a_failed_start_of};
use crate::work::{W, answer_with_w_held_for};

const HOUR: Duration = Duration::from_secs(3_600);

fn asked_now_for(seconds: u64) -> Hold {
    Hold {
        seconds,
        asked: Moment::now(),
    }
}

#[test]
fn the_edge_of_the_hold() {
    let hold = asked_now_for(40);
    for (gone, is_time) in [(10_000, true), (10_500, false), (11_000, false)] {
        let gone = Duration::from_millis(gone);
        let now = Moment {
            on_the_steady_clock: hold.asked.on_the_steady_clock + gone,
            by_the_day: hold.asked.by_the_day + gone,
        };

        assert_eq!(hold.has_time_for_a_start_at(&now), is_time, "{gone:?}");
    }
}

#[test]
fn the_computer_slept() {
    let hold = asked_now_for(300);
    let now = Moment {
        on_the_steady_clock: hold.asked.on_the_steady_clock + Duration::from_secs(3),
        by_the_day: hold.asked.by_the_day + 2 * HOUR,
    };

    assert!(!hold.has_time_for_a_start_at(&now));
}

#[test]
fn the_time_of_the_day_was_set_back() {
    let hold = asked_now_for(300);
    for (gone, is_time) in [(280, false), (3, true)] {
        let now = Moment {
            on_the_steady_clock: hold.asked.on_the_steady_clock + Duration::from_secs(gone),
            by_the_day: hold.asked.by_the_day - HOUR,
        };

        assert_eq!(hold.has_time_for_a_start_at(&now), is_time, "{gone}");
    }
}

#[test]
fn the_answer_came_late() {
    let server = TestServer::with(vec![
        Reply {
            at_once: Vec::new(),
            then: Then::After(
                Duration::from_secs(5),
                answer(200, &answer_with_w_held_for(33)),
            ),
        },
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();

    let ran = ran_on(&computer_of(&server, &agent));

    assert_eq!(ran.status, Some(1));
    assert_eq!(agent.works_started(), [""; 0]);
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_failed_start_of(W, "hold-too-short")
        ]
    );
}
