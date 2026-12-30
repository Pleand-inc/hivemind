#![cfg(test)]

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use hivemind::moment::Moment;
use hivemind::own_folder::OwnFolder;
use hivemind::watch::Clock;
use hivemind::watcher;

use crate::computer::Computer;
use crate::processes::{LONGEST_WAIT, wait_for};
use crate::runs::in_the_environment_of_a_test;
use crate::server::TestServer;

const WORKS: &str = "WORKS_OF_THE_WATCHERS";
const FILE_OF_THE_ADDRESS: &str = "FILE_OF_THE_ADDRESS";
const THE_SECOND_IS_OVER: [u8; 1] = [0];

type Second = [u8; 8];

pub struct WatcherInStep {
    second: u64,
    clock: TcpStream,
}

fn second_on(clock: &TcpStream) -> Duration {
    let mut second = Second::default();
    loop {
        let given = clock.peek(&mut second).unwrap();
        assert_ne!(given, 0, "the test is over");
        if given == second.len() {
            return Duration::from_secs(u64::from_be_bytes(second));
        }
    }
}

fn wait_for_the_next_second_on(mut clock: &TcpStream) {
    clock.read_exact(&mut Second::default()).unwrap();
    clock.write_all(&THE_SECOND_IS_OVER).unwrap();
    second_on(clock);
}

fn clock_that_the_test_moves(clock: &TcpStream) -> Clock<impl Fn() -> Moment, impl Fn(Duration)> {
    let began = Moment::now();
    Clock {
        now: move || {
            let gone = second_on(clock);
            Moment {
                on_the_steady_clock: began.on_the_steady_clock + gone,
                by_the_day: began.by_the_day + gone,
            }
        },
        pause: move |time: Duration| {
            for _ in 0..time.as_secs() {
                wait_for_the_next_second_on(clock);
            }
        },
    }
}

fn tell_the_test(address: &str) {
    let file = env::var(FILE_OF_THE_ADDRESS).unwrap();
    let unfinished = format!("{file}.new");
    fs::write(&unfinished, address).unwrap();
    fs::rename(unfinished, file).unwrap();
}

#[test]
#[ignore = "a test starts it as watchers"]
fn watchers_whose_clocks_a_test_moves() {
    let own = OwnFolder::of(Path::new(&env::var_os("HOME").unwrap()));
    let works = env::var(WORKS).unwrap();
    let clocks = TcpListener::bind("127.0.0.1:0").unwrap();
    tell_the_test(&clocks.local_addr().unwrap().to_string());
    thread::scope(|scope| {
        for work in works.split(' ') {
            let own = own.clone();
            let (clock, _) = clocks.accept().unwrap();
            scope.spawn(move || {
                watcher::watch(own, OsStr::new(work), &clock_that_the_test_moves(&clock)).unwrap();
            });
        }
    });
}

pub fn watchers_in_step<const COUNT: usize>(
    computer: &Computer,
    works: [&str; COUNT],
) -> [WatcherInStep; COUNT] {
    let address = computer.home().join("address-of-the-clocks");
    let mut command = Command::new(env::current_exe().unwrap());
    command.args([
        "--ignored",
        "--exact",
        "watching_a_session::in_step::watchers_whose_clocks_a_test_moves",
    ]);
    let mut process = in_the_environment_of_a_test(computer, command)
        .env(WORKS, works.join(" "))
        .env(FILE_OF_THE_ADDRESS, &address)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    thread::spawn(move || process.wait().unwrap());
    let address = wait_for("the watchers", || fs::read_to_string(&address).ok());
    works.map(|_| WatcherInStep::with(TcpStream::connect(&address).unwrap()))
}

impl WatcherInStep {
    fn with(clock: TcpStream) -> Self {
        clock.set_nodelay(true).unwrap();
        clock.set_read_timeout(Some(LONGEST_WAIT)).unwrap();
        let mut watcher = Self { second: 0, clock };
        watcher.gives_its_second();
        watcher.ends_its_second();
        watcher
    }

    fn gives_its_second(&mut self) {
        self.clock.write_all(&self.second.to_be_bytes()).unwrap();
    }

    pub fn begins_a_second(&mut self) {
        self.second += 1;
        self.gives_its_second();
    }

    pub fn ends_its_second(&mut self) {
        self.clock.read_exact(&mut [0; 1]).unwrap();
    }

    pub fn said_until(&mut self, second: u64, server: &TestServer) -> Vec<(u64, String)> {
        let mut said = Vec::new();
        while self.second < second {
            self.begins_a_second();
            self.ends_its_second();
            let in_this_second = server.arrivals_since_the_last_look();
            said.extend(in_this_second.into_iter().map(|said| (self.second, said)));
        }
        said
    }
}

pub fn said_in_the_next_second_of(
    watchers: &mut [WatcherInStep],
    server: &TestServer,
) -> Vec<String> {
    for watcher in &mut *watchers {
        watcher.begins_a_second();
    }
    for watcher in watchers {
        watcher.ends_its_second();
    }
    server.arrivals_since_the_last_look()
}
