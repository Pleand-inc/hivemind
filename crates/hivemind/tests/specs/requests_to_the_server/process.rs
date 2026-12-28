#![cfg(test)]

use std::env;
use std::process::Command;

use hivemind::address::Address;
use hivemind::key;
use hivemind::requests::Server;

use crate::computer::Computer;
use crate::work::KEY;

const ADDRESS: &str = "HIVEMIND_TEST_ADDRESS";

pub fn process_that_asks(address: &str) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .args([
            "--ignored",
            "--exact",
            "requests_to_the_server::process::one_request_in_a_process_of_its_own",
        ])
        .env(ADDRESS, address);
    command
}

#[test]
#[ignore = "other tests start it with an environment of its own"]
fn one_request_in_a_process_of_its_own() {
    let computer = Computer::with_the_key(KEY);
    let key = key::of_this_computer(&computer.own()).unwrap();
    let address = Address::of(&env::var(ADDRESS).unwrap()).unwrap();
    println!("{:?}", Server::at(address, key).next_work());
}
