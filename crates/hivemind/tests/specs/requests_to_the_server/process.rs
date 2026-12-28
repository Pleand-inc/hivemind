#![cfg(test)]

use std::env;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use hivemind::requests::Step;

use super::certificates::Authority;
use super::{ANSWER_WITH_W, server_at, w};
use crate::computer::{Computer, PROGRAM};
use crate::processes::children_of;
use crate::server::{Reply, TestServer};

const ADDRESS: &str = "HIVEMIND_TEST_ADDRESS";
const ACT: &str = "HIVEMIND_TEST_ACT";
const PROXIES: [&str; 6] = [
    "ALL_PROXY",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "all_proxy",
    "https_proxy",
    "http_proxy",
];
const LONGEST_WAIT: Duration = Duration::from_secs(8);

pub enum Act {
    Ask,
    Tell,
}

impl Act {
    const fn word(&self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Tell => "tell",
        }
    }
}

pub fn process_of(act: &Act, address: &str) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .args([
            "--ignored",
            "--exact",
            "requests_to_the_server::process::one_request_in_a_process_of_its_own",
        ])
        .env(ADDRESS, address)
        .env(ACT, act.word())
        .env_remove("NO_PROXY")
        .env_remove("no_proxy");
    for proxy in PROXIES {
        command.env_remove(proxy);
    }
    command
}

#[test]
#[ignore = "other tests start it with an environment of its own"]
fn one_request_in_a_process_of_its_own() {
    let server = server_at(&env::var(ADDRESS).unwrap());
    if env::var(ACT).unwrap() == Act::Ask.word() {
        println!("{:?}", server.next_work());
    } else {
        println!("{:?}", server.tell(Step::SessionStarted, &w()));
    }
}

fn sockets_of(process: &Child) -> String {
    let output = Command::new("lsof")
        .args(["-nP", "-a", "-i", "-p", &process.id().to_string()])
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

fn sockets_while_connected(process: &Child) -> String {
    let start = Instant::now();
    loop {
        let sockets = sockets_of(process);
        if sockets.contains("ESTABLISHED") {
            return sockets;
        }
        assert!(start.elapsed() < LONGEST_WAIT, "it never connected");
        thread::sleep(Duration::from_millis(50));
    }
}

fn end(mut process: Child) {
    process.kill().unwrap();
    process.wait().unwrap();
}

#[test]
fn a_proxy_in_the_environment() {
    for proxy in PROXIES {
        for act in [Act::Ask, Act::Tell] {
            let second = TestServer::with(vec![Reply::of(500, "")]);
            let plain = TestServer::with(vec![Reply::of(200, ANSWER_WITH_W)]);
            let over_tls = Authority::new().server_for("localhost");

            for address in [plain.address(), over_tls.address_over_tls()] {
                process_of(&act, &address)
                    .env(proxy, second.address())
                    .output()
                    .unwrap();
            }

            assert_eq!(plain.seen().requests.len(), 1, "{proxy}");
            assert_eq!(over_tls.seen().connections, 1, "{proxy}");
            assert_eq!(second.seen().connections, 0, "{proxy}");
        }
    }
}

#[test]
fn a_program_that_waits_for_the_server_does_not_listen() {
    for act in [Act::Ask, Act::Tell] {
        let server = TestServer::with(vec![Reply::silence()]);
        let process = process_of(&act, &server.address())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();

        let sockets = sockets_while_connected(&process);
        end(process);

        assert!(!sockets.contains("LISTEN"), "{sockets}");
        assert_eq!(server.seen().requests.len(), 1);
    }
}

#[test]
fn no_other_program_sends_the_requests() {
    for act in [Act::Ask, Act::Tell] {
        let server = TestServer::with(vec![Reply::silence()]);
        let process = process_of(&act, &server.address())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();

        sockets_while_connected(&process);
        let children = children_of(process.id());
        end(process);

        assert_eq!(children, "");
        assert_eq!(server.seen().requests.len(), 1);
    }
}

#[test]
fn a_program_that_waits_for_a_key_does_not_listen() {
    let process = Computer::new()
        .at_home(PROGRAM)
        .args(["key", "set"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(500));

    let sockets = sockets_of(&process);
    end(process);

    assert_eq!(sockets, "");
}
