#![cfg(test)]

use std::fs;

use crate::updating_the_program::{FIRST, NEWEST, SECOND, Updating};

#[test]
fn a_release_that_is_not_on_the_computer() {
    for in_use in [FIRST, NEWEST] {
        let updating = Updating::after_the_installation_of(&[in_use]);

        updating.updates(&[SECOND]).done();

        assert_eq!(updating.computer.version_at_the_place(), "hivemind 0.6.0\n");
        assert_eq!(
            updating.origin.files_asked_for(),
            [
                "download/v0.6.0/install.sh",
                "download/v0.6.0/SHA256SUMS",
                "download/v0.6.0/hivemind-linux-amd64.tar.gz",
            ],
            "{in_use}"
        );
    }
}

#[test]
fn the_way_back_without_a_network() {
    let updating = Updating::after_the_installation_of(&[FIRST, SECOND]);
    updating.origin.gives_no_answer();

    updating.updates(&[FIRST]).done();

    assert_eq!(updating.origin.asked(), "");
    assert_eq!(updating.computer.version_at_the_place(), "hivemind 0.5.0\n");
    assert_eq!(updating.computer.versions(), [FIRST, SECOND]);
}

#[test]
fn the_version_in_use() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    updating.origin.gives_no_answer();

    let said = updating.updates(&[FIRST]).done().said();

    assert!(said.contains("hivemind 0.5.0 is in use already"), "{said}");
    assert_eq!(updating.origin.asked(), "");
}

#[test]
fn a_damaged_version() {
    let updating = Updating::after_the_installation_of(&[SECOND, FIRST]);
    fs::remove_file(updating.computer.program_of(SECOND)).unwrap();

    updating.updates(&[SECOND]).done();

    assert_eq!(updating.computer.version_at_the_place(), "hivemind 0.6.0\n");
    assert_eq!(
        updating.origin.files_asked_for(),
        [
            "download/v0.6.0/SHA256SUMS",
            "download/v0.6.0/hivemind-linux-amd64.tar.gz",
        ]
    );
}
