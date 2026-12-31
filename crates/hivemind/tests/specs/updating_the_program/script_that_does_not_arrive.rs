#![cfg(test)]

use std::fs;

use crate::installing_the_program::Installed;
use crate::updating_the_program::{FIRST, NEWEST, Updating};

const SCRIPT: &str = "install.sh";

fn assert_that_nothing_of_the_script_ran(updating: &Updating, tried: &Installed) {
    let refusal = tried.refusal();
    for part in [
        "download",
        "failed",
        "https://github.com/Pleand-inc/hivemind/releases/latest/download/install.sh",
    ] {
        assert!(refusal.contains(part), "{refusal}");
    }
    assert_eq!(tried.said(), "");
    assert!(!updating.origin.path("ran").exists());
}

#[test]
fn a_script_that_does_not_arrive() {
    let goes_wrong: [fn(&Updating); 2] = [
        |updating| fs::remove_file(updating.origin.served(NEWEST, SCRIPT)).unwrap(),
        |updating| {
            let line = format!(": > '{}'\n", updating.origin.path("ran").display());
            fs::write(updating.origin.served(NEWEST, SCRIPT), line.repeat(20)).unwrap();
            updating.origin.breaks_off(NEWEST, SCRIPT);
        },
    ];
    for goes_wrong in goes_wrong {
        let updating = Updating::after_the_installation_of(&[FIRST]);
        let before = updating.computer.local_as_it_is();
        goes_wrong(&updating);

        let tried = updating.updates(&[]);

        assert_that_nothing_of_the_script_ran(&updating, &tried);
        assert_eq!(updating.computer.local_as_it_is(), before);
    }
}

#[test]
fn no_curl_is_in_path() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    let before = updating.computer.local_as_it_is();

    let output = updating
        .command_of(&updating.computer.place(), &[])
        .env("PATH", updating.origin.path("given-in"))
        .output()
        .unwrap();

    assert_that_nothing_of_the_script_ran(&updating, &Installed { output });
    assert_eq!(updating.computer.local_as_it_is(), before);
}
