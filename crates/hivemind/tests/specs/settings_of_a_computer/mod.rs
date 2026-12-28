#![cfg(test)]

mod addresses;
mod folders;
mod keys;
mod settings;

use crate::runs::{computer_with, ran_on};
use crate::server::TestServer;

fn errors_of_a_run_refused_with(settings_at: impl FnOnce(&str) -> String) -> String {
    let server = TestServer::that_gives_w();
    let settings = settings_at(&server.address());
    let computer = computer_with(&settings);

    let ran = ran_on(&computer);

    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{settings}: {errors}");
    assert_eq!(ran.output, "", "{settings}");
    assert_eq!(server.seen().connections, 0, "{settings}");
    assert!(
        errors.contains(computer.settings_file().to_str().unwrap()),
        "{settings}: {errors}"
    );
    errors
}

fn assert_refused_for(key: &str, settings_at: impl FnOnce(&str) -> String) {
    let errors = errors_of_a_run_refused_with(settings_at);
    assert!(errors.contains(&format!("\"{key}\"")), "{key}: {errors}");
}
