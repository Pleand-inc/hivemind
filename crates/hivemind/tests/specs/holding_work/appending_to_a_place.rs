#![cfg(test)]

use crate::appending::{
    Appending, FREE, HELD, Listed, NOT_READ_IN_ACME, OF_ACME, OF_LIFTS, OF_NONE, THE_THREE_PARTS,
    appends, appends_oil_it, done_after, requests_for_a_free_work, requests_for_a_held_work,
    the_list,
};
use crate::session_on_the_record::{
    APPEND, NAME, S, assert_done, assert_holds_each, path_of, path_of_the_holder,
};

const LIFTS: &str = "organization=Lifts%20%26%20Sons";
const ACME: &str = "organization=Acme";
const NONE: &str = "organization=";
const IN_LIFTS: [&str; 2] = ["--organization", "Lifts & Sons"];
const IN_ACME: [&str; 2] = ["--organization", "Acme"];
const IN_ORG_1: [&str; 2] = ["--organization", "org-1"];
const IN_NONE: [&str; 1] = ["--without-organization"];
const NOT_KNOWN_WHO_HOLDS_IT: &str = "It is not known whether this session holds the work.";
const EMPTY: Listed = Listed { free: &[], ..FREE };

fn appends_with(list: Listed, options: &[&str], answered: &str) -> Appending {
    appends(done_after(list, answered), &APPEND.words_with(options))
}

fn requests_with(query: &str) -> [String; 4] {
    let holder = path_of_the_holder(S);
    [
        the_list(),
        format!("PUT {holder}?{query} {{}}"),
        format!("PATCH {}&{query} {THE_THREE_PARTS}", path_of("")),
        format!("DELETE {holder}?{query} "),
    ]
}

fn line_after_the_list_alone(list: Listed, options: &[&str]) -> String {
    let appending = appends_with(list, options, "");
    assert_eq!(appending.said, [the_list()]);
    let line = appending.line();
    assert_holds_each(
        &line,
        &["This command wrote nothing for the work move-the-button."],
    );
    line
}

#[test]
fn a_work_that_this_session_holds_in_an_organization() {
    for (place, query) in [(OF_LIFTS, LIFTS), (OF_NONE, NONE)] {
        let yours: &'static [&'static str] = if place == OF_LIFTS {
            &[OF_LIFTS]
        } else {
            &[OF_NONE]
        };

        let appending = appends_with(Listed { yours, ..HELD }, &[], place);

        assert_done(&appending.ran);
        assert_eq!(appending.said, requests_with(query)[..3]);
    }
}

#[test]
fn a_work_of_this_name_in_another_place() {
    let held_in_acme = Listed {
        yours: &[OF_ACME],
        ..FREE
    };
    for (list, options, answered, query) in [
        (
            Listed {
                free: &[OF_LIFTS],
                ..held_in_acme
            },
            &IN_LIFTS[..],
            OF_LIFTS,
            LIFTS,
        ),
        (
            Listed {
                free: &[OF_NONE],
                ..held_in_acme
            },
            &IN_NONE,
            OF_NONE,
            NONE,
        ),
    ] {
        let appending = appends_with(list, options, answered);

        assert_done(&appending.ran);
        assert_eq!(appending.said, requests_with(query));
    }
}

#[test]
fn the_place_of_the_option() {
    for (yours, options, answered, query) in [
        (&[OF_ACME], &IN_ACME[..], OF_ACME, ACME),
        (&[OF_NONE], &IN_NONE, OF_NONE, NONE),
    ] {
        let appending = appends_with(Listed { yours, ..HELD }, options, answered);

        assert_done(&appending.ran);
        assert_eq!(appending.said, requests_with(query)[..3]);
    }
}

#[test]
fn a_work_of_this_name_without_an_organization_beside_a_named_one() {
    let list = Listed {
        yours: &[OF_NONE],
        ..HELD
    };

    let appending = appends_with(list, &IN_ACME, OF_ACME);

    assert_done(&appending.ran);
    assert_eq!(appending.said, requests_with(ACME));
}

#[test]
fn a_work_that_nobody_holds_in_an_organization() {
    let list = Listed {
        free: &[OF_ACME],
        ..FREE
    };

    let appending = appends_with(list, &[], OF_ACME);

    assert_done(&appending.ran);
    assert_eq!(appending.said, requests_for_a_free_work());
}

#[test]
fn a_work_for_which_the_list_gives_no_place() {
    let without_an_option = appends_oil_it(done_after(HELD, ""));
    let without_an_organization = appends_with(HELD, &IN_NONE, "");

    assert_done(&without_an_option.ran);
    assert_eq!(without_an_option.said, requests_for_a_held_work());
    assert_done(&without_an_organization.ran);
    assert_eq!(without_an_organization.said, requests_with(NONE)[..3]);
}

#[test]
fn works_of_this_name_in_two_places() {
    let list = Listed {
        yours: &[OF_LIFTS, OF_NONE],
        ..HELD
    };

    let line = line_after_the_list_alone(list, &[]);

    assert_holds_each(
        &line,
        &[
            "This session holds a work of this name in more than one place.",
            "has to name one: --organization 'Lifts & Sons' or --without-organization.",
        ],
    );
}

#[test]
fn a_place_that_was_not_read() {
    let not_read = Listed {
        beside: NOT_READ_IN_ACME,
        ..EMPTY
    };
    for (yours, options) in [
        (&[][..], &[][..]),
        (&[], &IN_ACME),
        (&[], &IN_LIFTS),
        (&[], &IN_NONE),
        (&[OF_LIFTS], &[]),
    ] {
        let line = line_after_the_list_alone(Listed { yours, ..not_read }, options);

        assert_holds_each(
            &line,
            &[
                "The server could not read each place.",
                "missing from the list: Acme.",
                NOT_KNOWN_WHO_HOLDS_IT,
                "The command can be run again with the same words.",
            ],
        );
    }
}

#[test]
fn a_place_that_was_not_read_beside_the_one_of_the_option() {
    let not_read = Listed {
        beside: NOT_READ_IN_ACME,
        ..EMPTY
    };
    for list in [
        Listed {
            free: &[OF_LIFTS],
            ..not_read
        },
        Listed {
            yours: &[OF_LIFTS],
            ..not_read
        },
        Listed {
            others: &[OF_LIFTS],
            ..not_read
        },
    ] {
        let appending = appends_with(list, &IN_LIFTS, OF_LIFTS);

        assert_eq!(appending.said[1], requests_with(LIFTS)[1]);
    }
}

#[test]
fn an_organization_that_is_named_by_its_identifier() {
    let held = Listed {
        yours: &[OF_ACME, OF_LIFTS],
        ..HELD
    };
    let free = Listed {
        free: &[OF_ACME],
        ..FREE
    };

    let line = line_after_the_list_alone(held, &IN_ORG_1);
    let appending = appends_with(free, &IN_ORG_1, r#","organization":"org-1""#);

    assert_holds_each(
        &line,
        &[
            NAME,
            "This session holds a work of this name, which `--organization Acme` and `--organization 'Lifts & Sons'` name",
            "It is not known whether `--organization org-1` names the same organization",
        ],
    );
    assert_done(&appending.ran);
    assert_eq!(appending.said, requests_with("organization=org-1"));
}
