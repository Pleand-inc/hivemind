#![cfg(test)]

mod answers;
mod asking;
mod certificates;
mod process;
mod redirects;
mod steps;
mod waiting;

use hivemind::address::Address;
use hivemind::identifier::Identifier;
use hivemind::key;
use hivemind::requests::{Failure, Reception, Server, Step, Work};

use crate::computer::Computer;
use crate::server::{Reply, Seen, TestServer};

const KEY: &str = "k-3f9a";
const W: &str = "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11";
const ANSWER_WITH_W: &str = r#"{"work":{"id":"0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","kind":"session","heldForSeconds":300,"asks":"Move the button to the left"}}"#;

fn server_at(address: &str) -> Server {
    let computer = Computer::with_the_key(KEY);
    let key = key::of_this_computer(&computer.own()).unwrap();
    Server::at(Address::of(address).unwrap(), key)
}

fn w() -> Identifier {
    Identifier::of(W).unwrap()
}

fn asked_with(reply: Reply) -> (Result<Option<Work>, Failure>, Seen) {
    let server = TestServer::with(vec![reply]);
    let result = server_at(&server.address()).next_work();
    (result, server.seen())
}

fn told_with(reply: Reply, step: Step) -> (Result<Reception, Failure>, Seen) {
    let server = TestServer::with(vec![reply]);
    let result = server_at(&server.address()).tell(step, &w());
    (result, server.seen())
}
