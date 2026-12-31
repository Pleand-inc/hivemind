#![cfg(test)]

use crate::updating_the_program::{FIRST, Updating, hivemind_that_says};

#[test]
fn words_that_are_no_version() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    let before = updating.computer.local_as_it_is();
    for words in [
        &["v0.6.0"][..],
        &["latest"],
        &["0.6"],
        &["0.6.0-rc.1"],
        &["0.6.0.1"],
        &["../0.6.0"],
        &["--latest"],
        &[""],
        &["0.6.0", "0.7.0"],
    ] {
        let refused = updating.updates(words);

        let errors = refused.errors();
        assert_eq!(refused.output.status.code(), Some(2), "{words:?}: {errors}");
        assert!(
            errors.contains("takes one version of three numbers with dots between them"),
            "{words:?}: {errors}"
        );
        assert_eq!(updating.origin.asked(), "", "{words:?}");
        assert_eq!(updating.computer.local_as_it_is(), before, "{words:?}");
    }
}

#[test]
fn numbers_of_more_than_one_digit() {
    let updating = Updating::after_the_installation_of(&[FIRST]);
    updating
        .origin
        .releases("10.20.300", &hivemind_that_says("10.20.300"));

    updating.updates(&["10.20.300"]).done();

    assert_eq!(
        updating.computer.version_at_the_place(),
        "hivemind 10.20.300\n"
    );
}
