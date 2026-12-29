#![cfg(test)]

use std::process::Command;

use crate::computer::text_of;
use crate::repository::{section_of_the_readme, text_of_the_file, workflow};

const OLDEST: &str = "11.0";
const ON_A_MAC_WITH: &str = r#"
const [version, script] = process.argv.slice(1);
const parts = (text) => text.split(".").map(Number);
globalThis.system = {
  version: { ProductVersion: version },
  compareVersions(one, other) {
    const [left, right] = [parts(one), parts(other)];
    const at = [0, 1, 2].find((index) => (left[index] ?? 0) !== (right[index] ?? 0));
    return at === undefined ? 0 : Math.sign((left[at] ?? 0) - (right[at] ?? 0));
  },
};
globalThis.my = { result: {} };
const goesOn = (0, eval)(script);
console.log([goesOn, my.result.type, my.result.message].join("\n"));
"#;

fn between(text: &str, before: &str, after: &str) -> String {
    let (_, rest) = text.split_once(before).unwrap();
    rest.split_once(after).unwrap().0.to_owned()
}

#[test]
fn an_older_macos() {
    let distribution = text_of_the_file("release/macos/distribution.xml");
    let check = between(&distribution, "<installation-check script=\"", "\"/>");
    let script = between(&distribution, "<![CDATA[", "]]>");
    let refused = "false\nFatal\nhivemind needs macOS 11.0 or a newer one.\n";

    for (version, expected) in [
        ("10.15.7", refused),
        ("11.0", "true\n\n\n"),
        ("26.0", "true\n\n\n"),
    ] {
        let ran = Command::new("node")
            .args(["--input-type=commonjs", "--eval", ON_A_MAC_WITH, version])
            .arg(format!("{script}\n{check}"))
            .output()
            .unwrap();

        assert_eq!(text_of(&ran), expected, "{version}");
    }
}

#[test]
fn one_oldest_macos_in_each_file() {
    let distribution = text_of_the_file("release/macos/distribution.xml");
    let compared = between(&distribution, "ProductVersion, '", "'");
    let section = section_of_the_readme("## Installing");
    let macos = &workflow("release.yml").jobs["macos"];

    assert_eq!(compared, OLDEST);
    assert!(distribution.contains(&format!("needs macOS {OLDEST} or a newer one")));
    assert!(section.contains(&format!("needs macOS {OLDEST} or a newer one")));
    assert_eq!(macos.env["MACOSX_DEPLOYMENT_TARGET"], OLDEST);
    let step = "Fail when a half of the installed program needs another macOS than 11.0";
    let looking = macos.step(step).commands();
    for part in ["arm64 x86_64", "vtool -arch", r"minos 11\.0$"] {
        assert!(looking.contains(part), "{part}");
    }
}
