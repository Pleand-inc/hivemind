use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::closed_place::{ClosedPlace, OpenedPath};

const PROGRAM: &str = "bwrap";
const APART_FROM_THE_COMPUTER: [&str; 3] = ["--unshare-all", "--die-with-parent", "--new-session"];
const FOLDERS_OF_THE_SYSTEM: [&str; 7] =
    ["/usr", "/etc", "/opt", "/bin", "/sbin", "/lib", "/lib64"];

fn show(command: &mut Command, folder: &str) {
    if let Ok(target) = fs::read_link(folder) {
        command.arg("--symlink").arg(target).arg(folder);
    } else {
        command.args(["--ro-bind-try", folder, folder]);
    }
}

fn open(command: &mut Command, outside: &Path, inside: &Path) {
    command.arg("--ro-bind-try").arg(outside).arg(inside);
}

pub fn put_into_the_home(opened: &OpenedPath) -> io::Result<()> {
    fs::metadata(&opened.outside).map(drop)
}

#[must_use]
pub fn closing(place: &ClosedPlace) -> Command {
    let mut command = Command::new(PROGRAM);
    command.args(APART_FROM_THE_COMPUTER);
    for folder in FOLDERS_OF_THE_SYSTEM {
        show(&mut command, folder);
    }
    command
        .args(["--proc", "/proc", "--dev", "/dev", "--bind"])
        .arg(place.temporary())
        .arg("/tmp")
        .arg("--bind")
        .arg(&place.folder)
        .arg(&place.folder);
    for read in &place.reads {
        open(&mut command, read, read);
    }
    for opened in &place.opened_in_the_home {
        open(&mut command, &opened.outside, &opened.inside);
    }
    command.arg("--chdir").arg(place.code()).arg("--");
    command
}
