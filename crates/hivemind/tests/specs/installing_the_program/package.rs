#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

use crate::computer::{mode_of, text_of};
use crate::installing_the_program::{NOTICES, notices_of};
use crate::repository::root;

const VERSION: &str = "0.2.0";
const START_OF_A_FILE_OF_ATTRIBUTES: &str = "._";

struct Package {
    folder: TempDir,
}

fn said_by(command: &mut Command) -> String {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", text_of(&output));
    text_of(&output)
}

impl Package {
    fn new() -> Self {
        let package = Self {
            folder: TempDir::new().unwrap(),
        };
        let folder = package.folder.path();
        let source = folder.join("hivemind.c");
        fs::write(&source, "int main(void) { return 0; }\n").unwrap();
        for processor in ["arm64", "x86_64"] {
            said_by(
                Command::new("cc")
                    .args(["-arch", processor, "-o"])
                    .arg(folder.join(processor))
                    .arg(&source),
            );
        }
        fs::write(folder.join("notices"), notices_of(VERSION)).unwrap();
        said_by(
            Command::new("sh")
                .arg(root().join("release/macos/build-pkg.sh"))
                .args(["arm64", "x86_64", "notices", VERSION, "files"])
                .current_dir(folder),
        );
        said_by(
            Command::new("pkgutil")
                .arg("--expand")
                .args(["files/hivemind-macos.pkg", "expanded"])
                .current_dir(folder),
        );
        package
    }

    fn expanded(&self) -> PathBuf {
        self.folder.path().join("expanded")
    }

    fn scripts(&self) -> PathBuf {
        self.expanded().join("hivemind.pkg/Scripts")
    }
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with(START_OF_A_FILE_OF_ATTRIBUTES))
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn a_mac_with_apple_silicon_and_without_rosetta() {
    let package = Package::new();

    let distribution = fs::read_to_string(package.expanded().join("Distribution")).unwrap();

    assert!(distribution.contains(r#"hostArchitectures="arm64,x86_64""#));
    assert!(distribution.contains(r#"version="0.2.0""#));
    assert!(distribution.contains(r#"<installation-check script="isNewEnough()"/>"#));
}

#[test]
fn what_the_package_brings() {
    let package = Package::new();
    let scripts = package.scripts();

    assert_eq!(names_in(&scripts), [NOTICES, "hivemind", "postinstall"]);
    assert_eq!(
        names_in(&package.expanded().join("hivemind.pkg")),
        ["PackageInfo", "Scripts"]
    );
    assert_eq!(
        fs::read_to_string(scripts.join(NOTICES)).unwrap(),
        notices_of(VERSION)
    );
    assert_eq!(
        fs::read(scripts.join("postinstall")).unwrap(),
        fs::read(root().join("release/macos/postinstall")).unwrap()
    );
    assert_eq!(mode_of(&scripts.join("postinstall")), 0o755);
}

#[test]
fn the_signature_of_each_half() {
    let package = Package::new();
    let program = package.scripts().join("hivemind");

    let processors = said_by(Command::new("lipo").arg("-archs").arg(&program));
    assert_eq!(processors.trim(), "x86_64 arm64");
    said_by(
        Command::new("codesign")
            .args(["--verify", "--strict", "--all-architectures"])
            .arg(&program),
    );
    for processor in ["arm64", "x86_64"] {
        let signature = said_by(
            Command::new("codesign")
                .args(["-dv", "--arch", processor])
                .arg(&program),
        );
        for line in ["Signature=adhoc", "TeamIdentifier=not set"] {
            assert!(signature.lines().any(|said| said == line), "{signature}");
        }
    }
}
