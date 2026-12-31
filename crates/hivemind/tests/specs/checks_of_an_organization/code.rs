#![cfg(test)]

use std::fs;
use std::os::unix::fs::symlink;
use std::time::{Duration, Instant};

use hivemind::address::Address;
use hivemind::check::GivenCheck;
use hivemind::closed_place::ClosedPlace;
use hivemind::code_of_a_check::{CheckAtWork, NoCode};
use hivemind::key;
use hivemind::line_of_the_checks::{Reason, ToldCheck};
use hivemind::requests::Server;

use crate::computer_with_checks::{Checkout, ComputerWithChecks, check_of, git, returned};
use crate::processes::is_running;
use crate::server_of_checks::{SentCheck, ServerOfChecks};

const TIME_ALMOST_AS_LONG_AS_THE_LONGEST_MAKING: Duration = Duration::from_secs(597);
const COMMAND_THAT_NEVER_ANSWERS: &str = r#"echo "$$" > waiting; exec sleep 3600 #"#;

fn state_of(checkout: &Checkout) -> String {
    let status = git(
        &checkout.0,
        &["status", "--porcelain=v2", "--branch", "--ignored"],
    );
    let config = fs::read_to_string(checkout.0.join(".git/config")).unwrap();
    [status, config].join("\n")
}

#[test]
fn another_commit_than_the_checkout_has_out() {
    let computer = ComputerWithChecks::new();
    let checkout = &computer.checkout;
    let a = checkout.commit();
    checkout.commits("later", "two\n");
    checkout.writes("file", "changed\n");
    checkout.writes("untracked", "");
    checkout.writes("added", "");
    git(&checkout.0, &["add", "added"]);
    let before = state_of(checkout);

    let script = "git status --short; git log --format=%H; ls; cat file";
    let output = computer.output_of_the_check(check_of(&[(".", &a)], script));

    assert_eq!(output, format!("{a}\nfile\none\n"));
    assert_eq!(state_of(checkout), before);
}

#[test]
fn what_the_sender_added() {
    let computer = ComputerWithChecks::new();
    let a = computer.checkout.commit();
    let home = computer.computer.home();
    let sender = Checkout::cloned_from(&computer.checkout, home.join("sender"));
    let added = sender.commits("file", "added\n");
    let without_the_bundle = check_of(&[(".", &added)], "cat file");
    let with_the_bundle = SentCheck {
        bundle: Some(sender.bundle_of_what_came_after(&a)),
        ..without_the_bundle.clone()
    };

    assert_eq!(computer.output_of_the_check(with_the_bundle), "added\n");
    assert!(!computer.checkout.has(&added));

    assert_eq!(
        computer.end_of(without_the_bundle),
        returned("code-not-here")
    );
    assert!(!computer.checkout.has(&added));
}

#[test]
fn a_part_within_the_checkout() {
    let computer = ComputerWithChecks::new();
    let words = Checkout::at(computer.computer.home().join("words"));
    let engine = &computer.checkout;
    let from = words.0.to_str().unwrap();
    git(
        &engine.0,
        &["submodule", "add", "--quiet", from, "tools/words"],
    );
    let a = engine.commits_what_is_there();
    let submodule = engine.0.join("tools/words");
    let out = git(&submodule, &["rev-parse", "HEAD"]);
    let fetched = words.commits("file", "fetched\n");
    git(&submodule, &["fetch", "--quiet"]);
    let pushed = words.commits("file", "pushed\n");

    for (commit, text) in [(fetched, "fetched"), (pushed, "pushed")] {
        let output = computer.output_of_the_check(check_of(
            &[(".", &a), ("tools/words", &commit)],
            "cat file tools/words/file; git -C tools/words log --format=%H",
        ));

        assert_eq!(output, format!("one\n{text}\n{commit}\n"));
        assert_eq!(git(&submodule, &["rev-parse", "HEAD"]), out);
    }
}

#[test]
fn a_commit_that_was_pushed_since() {
    let computer = ComputerWithChecks::whose_checkout_is_made_by(|folder| {
        let remote = Checkout::at(folder.with_file_name("remote"));
        Checkout::cloned_from(&remote, folder)
    });
    let remote = Checkout(computer.computer.home().join("remote"));
    let pushed = remote.commits("file", "pushed\n");
    assert!(!computer.checkout.has(&pushed));

    let output = computer.output_of_the_check(check_of(&[(".", &pushed)], "cat file"));

    assert_eq!(output, "pushed\n");
}

#[test]
fn a_link_to_another_repository() {
    let computer = ComputerWithChecks::new();
    let other = Checkout::at(computer.computer.home().join("other"));
    let commit = other.commits("file", "of another repository\n");
    let tools = computer.checkout.0.join("tools");
    fs::create_dir(&tools).unwrap();
    symlink(&other.0, tools.join("words")).unwrap();

    let a = computer.checkout.commit();
    let end = computer.end_of(check_of(&[(".", &a), ("tools/words", &commit)], "true"));

    assert_eq!(end, returned("code-not-here"));
}

#[test]
fn a_remote_that_does_not_answer() {
    let server = ServerOfChecks::with(&[]);
    let computer = ComputerWithChecks::new();
    let checkout = &computer.checkout.0;
    let address = "ssh://example.com/engine";
    git(checkout, &["remote", "add", "origin", address]);
    let command = COMMAND_THAT_NEVER_ANSWERS;
    git(checkout, &["config", "core.sshCommand", command]);
    let sent = check_of(&[(".", &"0a".repeat(20))], "true").text();
    let given: GivenCheck = serde_json::from_str(&sent).unwrap();
    let check = given.read().unwrap();
    let server_of_the_run = Server::at(
        Address::of(&server.address()).unwrap(),
        key::of_this_computer(&computer.computer.own()).unwrap(),
    );
    let given_at = Instant::now()
        .checked_sub(TIME_ALMOST_AS_LONG_AS_THE_LONGEST_MAKING)
        .unwrap();
    let home = computer.computer.home();
    let mut at_work = CheckAtWork {
        told: ToldCheck::given_at(given_at, server_of_the_run, check.id.clone()),
        check,
        checkout: checkout.clone(),
        place: ClosedPlace::made_in(&computer.folder_of_c(), home, &[]).unwrap(),
    };

    let end = at_work.put_its_code_in_place();

    assert!(
        matches!(end, Err(NoCode::Returned(Reason::NotPrepared))),
        "{end:?}"
    );
    let waited = fs::read_to_string(checkout.join("waiting")).unwrap();
    assert!(!is_running(waited.trim()));
}
