#![cfg(test)]

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use nix::sys::socket::{Backlog, listen};

use super::ran_without_a_work_from;
use crate::agent::TestAgent;
use crate::runs::{Ran, computer_at, computer_of, ran_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, Then, answer, told_a_session_of};
use crate::work::{ANSWER_WITH_W, W};

const HEAD_OF_AN_ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n";
const LOOPBACK_ADDRESS_OF_NO_INTERFACE_ON_MACOS: &str = "127.0.0.2:4000";

pub fn slowly(at_once: &[u8], later: Vec<u8>) -> Reply {
    Reply {
        at_once: at_once.to_vec(),
        then: Then::OneByteEachSecond(later),
    }
}

pub fn head_without_a_body() -> Reply {
    Reply {
        at_once: HEAD_OF_AN_ANSWER.to_vec(),
        then: Then::Wait,
    }
}

pub fn assert_given_up_after_10_seconds(ran: &Ran) {
    assert!(
        (Duration::from_millis(9_900)..Duration::from_secs(12)).contains(&ran.lasted),
        "{:?}",
        ran.lasted
    );
    let errors = ran.errors();
    assert!(errors.contains("within 10 seconds"), "{errors}");
}

fn ran_without_a_step_taken_by(reply: Reply) -> Ran {
    let server = TestServer::with(vec![Reply::with_w(), reply]);
    let agent = TestAgent::that_starts_a_session();

    let ran = ran_on(&computer_of(&server, &agent));

    assert_eq!(ran.status, Some(1));
    let seen = server.seen();
    assert_eq!(seen.said(), [ASKED_FOR_A_WORK, &told_a_session_of(W)]);
    assert_eq!(seen.connections, 2);
    ran
}

fn ran_without_a_connection_to(address: &str) -> Ran {
    let agent = TestAgent::that_starts_a_session();

    let ran = ran_on(&computer_at(address, &agent));

    assert_eq!(ran.status, Some(1));
    assert_eq!(agent.works_started(), [""; 0]);
    ran
}

fn fill_the_queue_of(address: SocketAddr) -> Vec<TcpStream> {
    let connections: Vec<_> = (0..64)
        .map_while(|_| TcpStream::connect_timeout(&address, Duration::from_millis(500)).ok())
        .collect();
    assert!(connections.len() < 64, "the queue was never full");
    connections
}

pub struct ServerThatTakesNoConnection {
    pub address: String,
    _full_queue: Option<(TcpListener, Vec<TcpStream>)>,
}

impl ServerThatTakesNoConnection {
    pub fn new() -> Self {
        if cfg!(target_os = "macos") {
            return Self {
                address: format!("https://{LOOPBACK_ADDRESS_OF_NO_INTERFACE_ON_MACOS}"),
                _full_queue: None,
            };
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listen(&listener, Backlog::new(1).unwrap()).unwrap();
        let address = listener.local_addr().unwrap();
        let queue = fill_the_queue_of(address);
        Self {
            address: format!("https://{address}"),
            _full_queue: Some((listener, queue)),
        }
    }
}

#[test]
fn the_server_does_not_answer() {
    thread::scope(|scope| {
        for (to_the_question, to_the_step) in [
            (Reply::silence(), Reply::silence()),
            (
                slowly(b"", answer(200, ANSWER_WITH_W)),
                slowly(b"", answer(200, "")),
            ),
        ] {
            scope.spawn(|| {
                assert_given_up_after_10_seconds(&ran_without_a_work_from(to_the_question));
            });
            scope.spawn(|| {
                assert_given_up_after_10_seconds(&ran_without_a_step_taken_by(to_the_step));
            });
        }
    });
}

#[test]
fn the_body_of_an_answer_does_not_come() {
    thread::scope(|scope| {
        for reply in [
            head_without_a_body(),
            slowly(HEAD_OF_AN_ANSWER, vec![b' '; 100]),
        ] {
            scope.spawn(|| {
                assert_given_up_after_10_seconds(&ran_without_a_work_from(reply));
            });
        }
    });
}

#[test]
fn a_step_is_taken_without_the_body_of_its_answer() {
    let server = TestServer::with(vec![
        Reply::with_w(),
        head_without_a_body(),
        Reply::without_a_work(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);

    assert_eq!(ran_on(&computer).status, Some(0));
    assert_eq!(ran_on(&computer).status, Some(0));

    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_session_of(W), ASKED_FOR_A_WORK]
    );
}

#[test]
fn nothing_listens_at_the_address() {
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();

    let ran = ran_without_a_connection_to(&format!("http://{address}"));

    let errors = ran.errors();
    assert!(errors.contains("no answer"), "{errors}");
    assert!(ran.lasted < Duration::from_secs(12), "{:?}", ran.lasted);
}

#[test]
fn the_connection_is_never_taken() {
    let server = ServerThatTakesNoConnection::new();

    assert_given_up_after_10_seconds(&ran_without_a_connection_to(&server.address));
}

#[test]
fn the_handshake_of_tls_is_never_answered() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("https://{}", listener.local_addr().unwrap());

    assert_given_up_after_10_seconds(&ran_without_a_connection_to(&address));
}

#[test]
fn the_server_fails_at_once() {
    for reply in [Reply::of(500, ""), Reply::closed()] {
        ran_without_a_work_from(reply.clone());
        ran_without_a_step_taken_by(reply);
    }
}
