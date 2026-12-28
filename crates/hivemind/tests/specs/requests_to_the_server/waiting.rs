#![cfg(test)]

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use hivemind::requests::{Failure, Reception, Step};
use nix::sys::socket::{Backlog, listen};

use super::{ANSWER_WITH_W, asked_with, server_at, told_with};
use crate::server::{Reply, Then, answer};

const HEAD_OF_AN_ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n";
const LOOPBACK_ADDRESS_OF_NO_INTERFACE_ON_MACOS: &str = "127.0.0.2:4000";

fn slowly(at_once: &[u8], later: Vec<u8>) -> Reply {
    Reply {
        at_once: at_once.to_vec(),
        then: Then::OneByteEachSecond(later),
    }
}

fn head_without_a_body() -> Reply {
    Reply {
        at_once: HEAD_OF_AN_ANSWER.to_vec(),
        then: Then::Wait,
    }
}

fn assert_given_up_after_10_seconds(ask: impl FnOnce() -> Failure) {
    let start = Instant::now();
    let failure = ask();
    let waited = start.elapsed();

    assert!(
        (Duration::from_millis(9_900)..Duration::from_secs(12)).contains(&waited),
        "{waited:?}"
    );
    assert!(
        failure.to_string().contains("within 10 seconds"),
        "{failure}"
    );
}

fn assert_given_up_without_a_connection_to(host_and_port: &str) {
    let server = server_at(&format!("https://{host_and_port}"));
    assert_given_up_after_10_seconds(|| server.next_work().unwrap_err());
}

fn failure_and_one_request_of_asking(reply: Reply) -> Failure {
    let (result, seen) = asked_with(reply);
    assert_eq!(seen.requests.len(), 1);
    assert_eq!(seen.connections, 1);
    result.unwrap_err()
}

fn failure_and_one_request_of_telling(reply: Reply) -> Failure {
    let (result, seen) = told_with(reply, Step::SessionStarted);
    assert_eq!(seen.requests.len(), 1);
    assert_eq!(seen.connections, 1);
    result.unwrap_err()
}

fn fill_the_queue_of(address: SocketAddr) -> Vec<TcpStream> {
    let connections: Vec<_> = (0..64)
        .map_while(|_| TcpStream::connect_timeout(&address, Duration::from_millis(500)).ok())
        .collect();
    assert!(connections.len() < 64, "the queue was never full");
    connections
}

#[test]
fn the_server_does_not_answer() {
    thread::scope(|scope| {
        for reply in [Reply::silence(), slowly(b"", answer(200, ANSWER_WITH_W))] {
            let same = reply.clone();
            scope.spawn(|| {
                assert_given_up_after_10_seconds(|| failure_and_one_request_of_asking(reply));
            });
            scope.spawn(|| {
                assert_given_up_after_10_seconds(|| failure_and_one_request_of_telling(same));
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
                assert_given_up_after_10_seconds(|| failure_and_one_request_of_asking(reply));
            });
        }
    });
}

#[test]
fn a_step_is_taken_without_its_body() {
    let (result, seen) = told_with(head_without_a_body(), Step::SessionStarted);

    assert_eq!(result.unwrap(), Reception::Taken);
    assert_eq!(seen.requests.len(), 1);
}

#[test]
fn nothing_listens_at_the_address() {
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let start = Instant::now();

    let failure = server_at(&format!("http://{address}"))
        .next_work()
        .unwrap_err();

    assert!(matches!(failure, Failure::NoAnswer(_)));
    assert!(start.elapsed() < Duration::from_secs(12));
}

#[test]
fn the_connection_is_never_taken() {
    if cfg!(target_os = "macos") {
        assert_given_up_without_a_connection_to(LOOPBACK_ADDRESS_OF_NO_INTERFACE_ON_MACOS);
    } else {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listen(&listener, Backlog::new(1).unwrap()).unwrap();
        let address = listener.local_addr().unwrap();
        let _queue = fill_the_queue_of(address);
        assert_given_up_without_a_connection_to(&address.to_string());
    }
}

#[test]
fn the_handshake_of_tls_is_never_answered() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();

    assert_given_up_without_a_connection_to(&listener.local_addr().unwrap().to_string());
}

#[test]
fn the_server_fails_at_once() {
    for reply in [Reply::of(500, ""), Reply::closed()] {
        failure_and_one_request_of_asking(reply.clone());
        failure_and_one_request_of_telling(reply);
    }
}
