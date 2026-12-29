#![cfg(test)]

use std::env;
use std::ops::Range;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hivemind::moment::Moment;
use hivemind::own_folder::OwnFolder;
use hivemind::watch::Clock;
use hivemind::watcher;

use crate::computer::Computer;
use crate::processes::wait_until;
use crate::runs::{Started, in_the_environment_of_a_test, start};
use crate::server::{Arrival, Replies};
use crate::session::Session;
use crate::work::{W, w};

const TIMES: u32 = 5;
const WORK: &str = "WORK_OF_THE_WATCHER";

pub fn seconds(of_the_watcher: u64) -> Duration {
    Duration::from_secs(of_the_watcher) / TIMES
}

pub fn quick_time_of_the_day() -> SystemTime {
    UNIX_EPOCH + SystemTime::now().duration_since(UNIX_EPOCH).unwrap() * TIMES
}

fn quicker(began: &Moment) -> Moment {
    let gone = Moment::now().gone_since(began);
    Moment {
        on_the_steady_clock: began.on_the_steady_clock + gone.on_the_steady_clock * TIMES,
        by_the_day: quick_time_of_the_day(),
    }
}

pub fn quick_clock() -> Clock<impl Fn() -> Moment, impl Fn(Duration)> {
    let began = Moment::now();
    Clock {
        now: move || quicker(&began),
        pause: |time: Duration| thread::sleep(time / TIMES),
    }
}

#[test]
#[ignore = "a test starts it as a watcher"]
fn a_watcher_whose_clock_is_five_times_as_quick() {
    let own = OwnFolder::of(Path::new(&env::var_os("HOME").unwrap()));
    watcher::watch(own, &env::var_os(WORK).unwrap(), &quick_clock()).unwrap();
}

pub fn quick_watcher_on(computer: &Computer) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command.args([
        "--ignored",
        "--exact",
        "quick_watcher::a_watcher_whose_clock_is_five_times_as_quick",
    ]);
    let mut command = in_the_environment_of_a_test(computer, command);
    command.env(WORK, W).process_group(0);
    command
}

pub fn watching(computer: &Computer, command: &mut Command) -> Started {
    let watcher = start(command);
    wait_until("the watcher", || {
        watcher::is_there(&computer.own(), &w()).unwrap()
    });
    watcher
}

impl Session {
    pub fn that_lives_with(replies: Replies) -> Self {
        let session = Self::not_started_yet_and_answered_with(replies);
        let process = session.agent.leaves_a_session();
        session.computer.holds_a_session_of(W, process);
        session
    }

    pub fn is_watched(&self) -> Started {
        watching(&self.computer, &mut quick_watcher_on(&self.computer))
    }
}

pub fn said_in(arrivals: &[Arrival]) -> Vec<&str> {
    arrivals
        .iter()
        .map(|arrival| arrival.said.as_str())
        .collect()
}

pub fn heartbeats_in(arrivals: &[Arrival]) -> Vec<Arrival> {
    arrivals
        .iter()
        .filter(|arrival| arrival.is_a_heartbeat())
        .cloned()
        .collect()
}

pub fn said_beside_heartbeats_in(arrivals: &[Arrival]) -> Vec<&str> {
    arrivals
        .iter()
        .filter(|arrival| !arrival.is_a_heartbeat())
        .map(|arrival| arrival.said.as_str())
        .collect()
}

pub fn assert_that_from_one_heartbeat_to_the_next_go(
    limits: &Range<Duration>,
    arrivals: &[Arrival],
) {
    for pair in heartbeats_in(arrivals).windows(2) {
        let gone = pair[1].at - pair[0].at;
        assert!(limits.contains(&gone), "{gone:?} in {arrivals:#?}");
    }
}
