#![cfg(test)]

use crate::releases::PLACE_OF_THE_INSTALLED_PROGRAM;
use crate::repository::{section_of_the_readme, text_of_the_file, workflow};

const OLDEST: &str = "11.0";

#[test]
fn the_oldest_macos_of_each_half() {
    let macos = &workflow("release.yml").jobs["macos"];

    assert_eq!(macos.env["MACOSX_DEPLOYMENT_TARGET"], OLDEST);
    let step = "Fail when the installed program is not one of each processor for macOS 11.0";
    let looking = macos.step(step);
    assert_eq!(looking.env["PLACE"], PLACE_OF_THE_INSTALLED_PROGRAM);
    for part in [
        "for half in arm64 x86_64",
        r#"vtool -arch "$half" -show-build "$PLACE""#,
        r"minos 11\.0$",
    ] {
        assert!(looking.commands().contains(part), "{part}");
    }
}

#[test]
fn the_oldest_macos_that_a_person_is_told() {
    let expected = format!("needs macOS {OLDEST} or a newer one");

    for text in [
        text_of_the_file("release/install.sh"),
        section_of_the_readme("## Installing"),
    ] {
        assert!(text.contains(&expected), "{text}");
    }
}
