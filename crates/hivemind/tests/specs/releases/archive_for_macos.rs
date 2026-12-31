#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;

use crate::computer::{mode_of, text_of};
use crate::releases::NOTICES;
use crate::repository::root;

const TEXT_OF_THE_NOTICES: &str = "the notices";

pub struct ArchiveForMacos {
    folder: TempDir,
}

pub fn said_by(command: &mut Command) -> String {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", text_of(&output));
    text_of(&output)
}

impl ArchiveForMacos {
    pub fn new() -> Self {
        let archive = Self {
            folder: TempDir::new().unwrap(),
        };
        let folder = archive.folder.path();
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
        fs::write(folder.join("notices"), TEXT_OF_THE_NOTICES).unwrap();
        said_by(
            Command::new("sh")
                .arg(root().join("release/macos/build-archive.sh"))
                .args(["arm64", "x86_64", "notices", "files"])
                .current_dir(folder),
        );
        fs::create_dir(folder.join("unpacked")).unwrap();
        said_by(
            Command::new("tar")
                .args(["-xzf", "files/hivemind-macos.tar.gz", "-C", "unpacked"])
                .current_dir(folder),
        );
        archive
    }

    fn unpacked(&self, name: &str) -> PathBuf {
        self.folder.path().join("unpacked").join(name)
    }

    pub fn program(&self) -> PathBuf {
        self.unpacked("hivemind")
    }

    fn names_with_those_of_files_of_attributes(&self) -> String {
        said_by(
            Command::new("tar")
                .args(["--options", "!mac-ext", "-tzf"])
                .arg(self.folder.path().join("files/hivemind-macos.tar.gz")),
        )
    }
}

#[test]
fn what_the_archive_for_macos_holds() {
    let archive = ArchiveForMacos::new();

    assert_eq!(
        archive.names_with_those_of_files_of_attributes(),
        format!("hivemind\n{NOTICES}\n")
    );
    assert_eq!(mode_of(&archive.program()), 0o755);
    let notices = archive.unpacked(NOTICES);
    assert_eq!(mode_of(&notices), 0o644);
    assert_eq!(fs::read_to_string(notices).unwrap(), TEXT_OF_THE_NOTICES);
}

#[test]
fn both_processors() {
    let archive = ArchiveForMacos::new();

    let processors = said_by(Command::new("lipo").arg("-archs").arg(archive.program()));

    assert_eq!(processors.trim(), "x86_64 arm64");
}
