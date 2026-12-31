#![cfg(test)]

use std::process::Command;

use crate::releases::archive_for_macos::{ArchiveForMacos, said_by};

#[test]
fn the_signature_of_each_half() {
    let archive = ArchiveForMacos::new();

    said_by(
        Command::new("codesign")
            .args(["--verify", "--strict", "--all-architectures"])
            .arg(archive.program()),
    );
    for processor in ["arm64", "x86_64"] {
        let signature = said_by(
            Command::new("codesign")
                .args(["-dv", "--arch", processor])
                .arg(archive.program()),
        );
        for line in ["Signature=adhoc", "TeamIdentifier=not set"] {
            assert!(signature.lines().any(|said| said == line), "{signature}");
        }
    }
}
