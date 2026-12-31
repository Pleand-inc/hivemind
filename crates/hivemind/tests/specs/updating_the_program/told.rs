#![cfg(test)]

use crate::installing_the_program::AMD64;
use crate::updating_the_program::{FIRST, NEWEST, Updating};

#[test]
fn an_installation_that_succeeds() {
    let updating = Updating::after_the_installation_of(&[FIRST]);

    let said = updating.updates(&[]).done().said();

    for part in [
        NEWEST,
        updating.computer.place().to_str().unwrap(),
        "hivemind update 0.5.0",
    ] {
        assert!(said.contains(part), "{said}");
    }
}

#[test]
fn an_installation_that_fails() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    updating.origin.changes_a_byte_of(NEWEST, AMD64);

    let refused = updating.updates(&[]);

    assert_eq!(
        refused.refusal(),
        format!(
            "hivemind 0.7.0 was not installed: the checksum of {AMD64} differs from its line in SHA256SUMS\n"
        )
    );
    assert_eq!(refused.said(), "");
    assert_eq!(updating.computer.version_at_the_place(), "hivemind 0.5.0\n");
}

#[test]
fn a_script_that_ends_with_another_status_or_is_killed() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    let script = updating.origin.served(NEWEST, "install.sh");
    for (text, errors) in [
        ("exit 7\n", ""),
        ("kill -9 $$\n", "The install script was stopped: signal: 9"),
    ] {
        std::fs::write(&script, text).unwrap();

        let refusal = updating.updates(&[]).refusal();

        assert!(refusal.starts_with(errors), "{refusal}");
        assert_eq!(refusal.is_empty(), errors.is_empty(), "{refusal}");
    }
}
