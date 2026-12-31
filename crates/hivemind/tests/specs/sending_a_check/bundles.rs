#![cfg(test)]

use crate::computer_that_sends::ComputerThatSends;
use crate::computer_with_checks::{Checkout, git};

fn assert_that_the_bundle_holds_one_commit_on(before: &str, computer: &ComputerThatSends) {
    let body = computer.body_sent();
    assert_eq!(body.commit(), computer.checkout().commit());
    assert_eq!(body.commits_that_the_bundle_needs(), [before]);
}

#[test]
fn commits_that_were_not_pushed() {
    let computer = ComputerThatSends::new();
    let a = computer.checkout().commit();
    let b = computer.checkout().commits("file", "two\n");
    let c = computer.checkout().commits("file", "three\n");

    let body = computer.body_sent();

    assert_eq!(body.commit(), c);
    assert_eq!(body.commits_that_the_bundle_needs(), [a.as_str()]);
    let taken = computer.clone_that_took(&body);
    let sent = git(&taken.0, &["rev-list", &c, "--not", &a]);
    assert_eq!(sent, format!("{c}\n{b}"));
}

#[test]
fn a_branch_that_the_remote_does_not_have_any_more() {
    let computer = ComputerThatSends::new();
    let a = computer.checkout().commit();
    computer.checkout().commits("file", "two\n");
    computer.push("move");
    assert_eq!(computer.body_sent().bundle, None);

    git(&computer.remote, &["update-ref", "-d", "refs/heads/move"]);

    assert_that_the_bundle_holds_one_commit_on(&a, &computer);
}

#[test]
fn a_branch_that_went_back_at_the_remote() {
    let computer = ComputerThatSends::new();
    let a = computer.checkout().commit();
    computer.checkout().commits("file", "two\n");
    computer.push("move");

    git(&computer.remote, &["update-ref", "refs/heads/move", &a]);

    assert_that_the_bundle_holds_one_commit_on(&a, &computer);
}

#[test]
fn a_branch_that_went_on_at_the_remote() {
    let computer = ComputerThatSends::new();
    let another = Checkout::cloned_from(
        &Checkout(computer.remote.clone()),
        computer.home().join("another"),
    );
    let later = another.commits("file", "of another person\n");
    git(&another.0, &["push", "--quiet", "origin", "main"]);

    let body = computer.body_sent();

    assert!(!computer.checkout().has(&later));
    assert_eq!(body.commit(), computer.checkout().commit());
    assert_eq!(body.bundle, None);
}

#[test]
fn several_repositories() {
    let computer = ComputerThatSends::new();
    let checkout = computer.checkout();
    let parts = Checkout::at(checkout.0.join("parts"));
    checkout.commits_what_is_there();
    computer.push("main");
    checkout.writes("file", "changed\n");
    parts.writes("later", "new\n");
    let another = ComputerThatSends::another_computer_without_submodules(&computer);

    let output = computer
        .body_sent()
        .output_on(&another, "cat file parts/file parts/later");

    assert_eq!(output, "changed\none\nnew\n");
}
