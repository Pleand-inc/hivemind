#![cfg(test)]

use std::fs;

use crate::agent::{PRINT_THE_LIST_THAT_IS_KEPT, TestAgent};
use crate::computer::Computer;
use crate::server::TestServer;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{IDLE, ListedSession, WORKING, listed, sign_of};

fn loses_the_settings(computer: &Computer) {
    fs::remove_file(computer.settings_file()).unwrap();
}

fn gets_an_unknown_key_in_the_settings(computer: &Computer) {
    computer.replace_in_the_settings(r#""signs""#, r#""signals""#);
}

fn loses_the_key(computer: &Computer) {
    fs::remove_file(computer.key_file()).unwrap();
}

#[test]
fn a_computer_that_is_not_set_up() {
    for breaks in [
        loses_the_settings,
        gets_an_unknown_key_in_the_settings,
        loses_the_key,
    ] {
        let mut signs = ListedSession::new().timed();
        let computer = &signs.session.computer;
        let files = [computer.settings_file(), computer.key_file()]
            .map(|file| (fs::read(&file).unwrap(), file));
        breaks(computer);
        assert_eq!(signs.says_from_to(0, 60), []);
        assert_eq!(signs.session.agent.starts_of_the_list(), 0);

        for (bytes, file) in files {
            fs::write(file, bytes).unwrap();
        }

        assert_eq!(signs.says_at(70), [sign_of(S, IDLE)]);
    }
}

#[test]
fn another_server_key_and_list() {
    let mut signs = ListedSession::new().timed();
    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
    let server = TestServer::that_goes_on_after(Vec::new());
    let agent = TestAgent::that_starts_a_session();
    agent.lists_with(PRINT_THE_LIST_THAT_IS_KEPT);
    agent.keeps_as_the_list(&[listed("busy", S, &signs.window.open.process)]);
    let computer = &signs.session.computer;

    computer.replace_in_the_settings(&signs.session.server.address(), &server.address());
    computer.replace_in_the_settings(
        signs.session.agent.program_of_the_list().to_str().unwrap(),
        agent.program_of_the_list().to_str().unwrap(),
    );
    assert!(computer.set_key(b"k-77b2").status.success());

    assert_eq!(signs.says_at(10), [""; 0]);
    let seen = server.seen();
    assert_eq!(seen.said(), [sign_of(S, WORKING)]);
    assert_eq!(
        seen.requests[0].header("authorization"),
        Some("Bearer k-77b2")
    );
}
