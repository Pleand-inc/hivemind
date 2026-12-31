use std::ffi::OsString;
use std::io;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use crate::closed_place::{ClosedPlace, OpenedPath};

const PROGRAM: &str = "/usr/bin/sandbox-exec";

const CLOSED: &str = r#"(version 1)
(allow default)
(deny file-read-data)
(allow file-read-data
  (require-all
    (file-mode #o0004)
    (require-any
      (subpath "/Applications")
      (subpath "/Library")
      (subpath "/System")
      (subpath "/bin")
      (subpath "/opt")
      (subpath "/private/etc")
      (subpath "/private/var/db")
      (subpath "/private/var/select")
      (subpath "/sbin")
      (subpath "/usr")
      (literal "/"))))
(deny file-read-data (subpath "/System/Volumes"))
(deny file-read-data (subpath (param "PERSON")))
(allow file-read-data
  (literal "/dev")
  (literal "/dev/null")
  (literal "/dev/random")
  (literal "/dev/urandom")
  (literal "/dev/zero")
  (subpath "/dev/fd"))
(deny file-write*)
(allow file-read-data (subpath (param "PLACE")))
(allow file-write* (subpath (param "PLACE")))
(allow file-write-data (literal "/dev/null"))
(deny mach-lookup)
(allow mach-lookup (global-name "com.apple.system.opendirectoryd.libinfo"))
(allow mach-lookup (global-name "com.apple.system.notification_center"))
(deny mach-register)
(deny job-creation)
(deny lsopen)
(deny iokit-open)
(deny appleevent-send)
(deny ipc-posix-shm-read* (ipc-posix-name-prefix "apple.cfprefs"))
(deny sysctl-read (sysctl-name-prefix "kern.procargs"))
(deny process-info* (target others))
(allow process-info* (target same-sandbox))
(deny signal (target others))
(allow signal (target same-sandbox))
(deny network*)
(allow network* (local unix-socket (subpath (param "PLACE"))))
(allow network* (remote unix-socket (subpath (param "PLACE"))))
"#;

fn parameter(name: &str, path: &Path) -> OsString {
    let mut parameter = OsString::from(name);
    parameter.push("=");
    parameter.push(path);
    parameter
}

pub fn put_into_the_home(opened: &OpenedPath) -> io::Result<()> {
    symlink(&opened.outside, &opened.inside)
}

#[must_use]
pub fn closing(place: &ClosedPlace) -> Command {
    let mut profile = CLOSED.to_owned();
    let mut command = Command::new(PROGRAM);
    command
        .arg("-D")
        .arg(parameter("PLACE", &place.folder))
        .arg("-D")
        .arg(parameter("PERSON", &place.home_of_the_person));
    for (number, read) in place.reads.iter().enumerate() {
        let name = format!("READ_{number}");
        profile.push_str("(allow file-read-data (subpath (param \"");
        profile.push_str(&name);
        profile.push_str("\")))\n");
        command.arg("-D").arg(parameter(&name, read));
    }
    command.arg("-p").arg(profile).arg("--");
    command
}
