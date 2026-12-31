#![cfg(test)]

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use crate::computer_that_sends::ComputerThatSends;
use crate::runs::ran_with;
use crate::server_of_checks::ServerOfChecks;

const NO_TEXT: &[u8] = b"te\xffst";

#[test]
fn words_that_do_not_fit() {
    let computer = ComputerThatSends::new();
    let server = ServerOfChecks::with(&[]);
    computer.has_the_server(&server);
    let of_acme = ["--organization", "Acme"];
    let ends_after = |time| [&of_acme[..], &["--ends-after", time, "--", "make"]].concat();
    let command = "<command>";
    for (words, named) in [
        (vec!["--", "make"], "error: --organization"),
        (
            vec!["--organization", "", "--", "make"],
            "error: --organization",
        ),
        (of_acme.to_vec(), "error: <command>"),
        ([&of_acme[..], &["--"]].concat(), "error: <command>"),
        (
            [&of_acme[..], &["--", "", "test"]].concat(),
            "error: the command behind --",
        ),
        ([&of_acme[..], &["make", "test"]].concat(), command),
        (ends_after("0"), "error: --ends-after"),
        (ends_after("3601"), "error: --ends-after"),
        (ends_after("1.5"), "error: --ends-after"),
        (ends_after("x"), "error: --ends-after"),
    ] {
        let ran = ran_with(&mut computer.run_in(&computer.checkout().0, &words));

        assert_eq!(ran.status, Some(2), "{words:?}");
        assert!(ran.errors().contains(named), "{words:?}: {}", ran.errors());
    }
    let mut run = computer.run_in(
        &computer.checkout().0,
        &[&of_acme[..], &["--", "make"]].concat(),
    );
    let ran = ran_with(run.arg(OsStr::from_bytes(NO_TEXT)));
    assert_eq!(ran.status, Some(2));
    assert!(ran.errors().contains(command));
    assert_eq!(server.heard_until_now().len(), 0);
}
