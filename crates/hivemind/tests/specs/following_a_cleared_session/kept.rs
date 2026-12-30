#![cfg(test)]

use std::fs;
use std::time::Duration;

use super::{Window, cleared};
use crate::computer::mode_of;
use crate::leaving_a_session::assert_ends_without_a_word;
use crate::server::{Reply, TestServer};
use crate::session_on_the_record::S;

#[test]
fn what_a_note_holds() {
    let window = Window::answered_with(Vec::new());
    let folder = window.computer.home().join("Users/ada/engine");
    fs::create_dir_all(&folder).unwrap();

    let hook = cleared(S, window.hook().current_dir(&folder));

    assert_ends_without_a_word(&hook);
    assert_eq!(window.arrivals(), [""; 0]);
    let process = &window.open.process;
    let name = format!("{}-{}-{S}", process.number, process.began);
    assert_eq!(window.notes(), [name.as_str()]);
    let note = window.folder_of_the_notes().join(name);
    let boot = serde_json::to_string(&process.boot).unwrap();
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        format!(
            r#"{{"session":"{S}","process":{},"began":{},"boot":{boot}}}"#,
            process.number, process.began
        )
    );
    assert_eq!(mode_of(&note), 0o600);
    assert_eq!(mode_of(&window.folder_of_the_notes()), 0o700);
}

#[test]
fn a_server_that_does_not_answer() {
    let window = Window::at(TestServer::with(vec![Reply::silence()]));

    let hook = cleared(S, &mut window.hook());

    assert_ends_without_a_word(&hook);
    assert!(hook.lasted < Duration::from_secs(1), "{:?}", hook.lasted);
}

#[test]
fn a_note_that_cannot_be_written() {
    let window = Window::answered_with(Vec::new());
    fs::write(window.folder_of_the_notes(), "").unwrap();

    assert_ends_without_a_word(&cleared(S, &mut window.hook()));

    assert_eq!(window.arrivals(), [""; 0]);
}
