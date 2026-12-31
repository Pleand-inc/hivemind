#![cfg(test)]

use std::fmt::Write;
use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use tempfile::{NamedTempFile, TempDir};

use crate::computer::PROGRAM;
use crate::computer_with_checks::{ComputerWithChecks, SECRET, check_of, returned};
use crate::runs::{PATH, ran_with};
use crate::server_of_checks::{SentCheck, ServerOfChecks};

const WAY_TO_THE_CHECK: &str = ".hivemind";
const REACHES: &str = r#"
use Socket;
sub says { print $_[0] ? "reached\n" : "refused\n" }
my ($port, $path) = @ARGV;
socket(my $near, PF_INET, SOCK_STREAM, 0);
says(connect($near, sockaddr_in($port, inet_aton("127.0.0.1"))));
socket(my $file, PF_UNIX, SOCK_STREAM, 0);
says(connect($file, sockaddr_un($path)));
"#;

const REACHES_FAR: &str = r#"
use Socket;
sub says { print $_[0] ? "reached\n" : "refused\n" }
$SIG{ALRM} = sub { print "waited\n"; exit };
alarm 10;
socket(my $far, PF_INET, SOCK_STREAM, 0);
says(connect($far, sockaddr_in(443, inet_aton("1.1.1.1"))));
says(scalar gethostbyname("example.com"));
"#;

const SERVES_ITSELF: &str = r#"
use Socket;
socket(my $server, PF_INET, SOCK_STREAM, 0);
my $is_there = bind($server, sockaddr_in(0, inet_aton("127.0.0.1"))) && listen($server, 1);
socket(my $client, PF_INET, SOCK_STREAM, 0);
if ($is_there && connect($client, getsockname($server))) {
  accept(my $accepted, $server);
  syswrite($accepted, "answer\n");
  sysread($client, my $answer, 7);
  print $answer;
} else {
  print "refused\n";
}
"#;

const READS_ANOTHER_PROCESS: &str = r#"
my $process = $ARGV[0];
if ($^O eq "darwin") {
  my $name = pack("i3", 1, 49, $process);
  my $length = pack("Q", 100000);
  my $held = "\0" x 100000;
  syscall(202, $name, 3, $held, $length, 0, 0);
  print $held =~ s/\0+/ /gr, "\n";
} else {
  for my $file ("cmdline", "environ") {
    open(my $held, "<", "/proc/$process/$file") or next;
    print <$held>, "\n";
  }
}
"#;

fn perl(script: &str, arguments: &[&str]) -> Vec<String> {
    ["/usr/bin/perl", "-e", script]
        .iter()
        .chain(arguments)
        .map(|word| (*word).to_owned())
        .collect()
}

fn output_outside(words: &[String]) -> String {
    let output = Command::new(&words[0]).args(&words[1..]).output().unwrap();
    String::from_utf8_lossy(&output.stdout).into_owned()
}

impl ComputerWithChecks {
    fn output_of_the_command(&self, words: &[String]) -> String {
        self.output_of_the_check(SentCheck {
            command: words.to_vec(),
            ..self.check_with("")
        })
    }
}

#[cfg(target_os = "macos")]
fn private_file_beside_the_installed_programs() -> Option<NamedTempFile> {
    ["/opt/homebrew", "/usr/local", "/Applications"]
        .iter()
        .find_map(|folder| NamedTempFile::new_in(folder).ok())
}

#[cfg(target_os = "linux")]
const fn private_file_beside_the_installed_programs() -> Option<NamedTempFile> {
    None
}

#[test]
fn what_the_person_has() {
    let computer = ComputerWithChecks::new();
    let home = computer.computer.home();
    let shared = NamedTempFile::new_in("/tmp").unwrap();
    let beside = private_file_beside_the_installed_programs();
    let mut script = format!("cat {}/secret 2>/dev/null\n", home.display());
    for file in [Some(&shared), beside.as_ref()].into_iter().flatten() {
        fs::write(file.path(), SECRET).unwrap();
        writeln!(script, "cat {} 2>/dev/null", file.path().display()).unwrap();
    }
    writeln!(
        script,
        "ls -a {} /Users /home /System/Volumes/Data/Users 2>/dev/null\necho over",
        home.display()
    )
    .unwrap();

    let output = computer.output_of(&script);

    let names: Vec<_> = output
        .lines()
        .filter(|line| !line.ends_with(':') && !["", ".", "..", WAY_TO_THE_CHECK].contains(line))
        .collect();
    assert_eq!(names, ["over"]);
}

#[test]
fn the_variables() {
    let computer = ComputerWithChecks::new();
    let check = SentCheck {
        command: vec!["env".to_owned()],
        ..computer.check_with("")
    };
    let lists = computer.check_with(r#"ls -A "$HOME"; ls -A "$XDG_RUNTIME_DIR""#);
    let server = ServerOfChecks::with(&[check, lists]);
    computer.takes_checks_of(&server);
    let path = format!("{PATH}:/of-the-test");

    for _ in 0..2 {
        let ran = ran_with(computer.run().env("PATH", &path).env("TOKEN", SECRET));
        assert_eq!(ran.status, Some(0), "{}", ran.errors());
    }

    let output = server.next_end().output();
    let mut variables: Vec<_> = output
        .lines()
        .filter(|variable| !variable.starts_with("PWD="))
        .collect();
    variables.sort_unstable();
    let folder = fs::canonicalize(computer.folder_of_the_checks())
        .unwrap()
        .join(computer.folder_of_c().file_name().unwrap());
    let within = |name: &str| folder.join(name).display().to_string();
    assert_eq!(
        variables,
        [
            format!("HOME={}", within("home")),
            "LANG=C.UTF-8".to_owned(),
            format!("PATH={path}"),
            format!("TMPDIR={}", within("tmp")),
            format!("XDG_RUNTIME_DIR={}", within("run")),
        ]
    );
    assert_eq!(server.next_end().output(), "");
}

#[test]
fn what_it_writes() {
    let computer = ComputerWithChecks::new();
    let another = TempDir::new().unwrap();
    let of_this_test = another.path().file_name().unwrap().to_str().unwrap();
    let name = format!("written{of_this_test}");
    let folders = [
        computer.computer.home(),
        &computer.checkout.0,
        Path::new("/tmp"),
        another.path(),
    ];
    let mut script = String::new();
    for folder in folders {
        writeln!(script, "(echo x > {}/{name}) 2>/dev/null", folder.display()).unwrap();
    }
    write!(script, "echo x > {name}; cat {name}").unwrap();

    assert_eq!(computer.output_of(&script), "x\n");

    for folder in folders {
        assert!(!folder.join(&name).exists(), "{}", folder.display());
    }
}

#[test]
fn the_network() {
    let computer = ComputerWithChecks::new();
    let near = TcpListener::bind("127.0.0.1:0").unwrap();
    near.set_nonblocking(true).unwrap();
    let file = computer.computer.home().join("socket");
    let at_a_file = UnixListener::bind(&file).unwrap();
    at_a_file.set_nonblocking(true).unwrap();
    let port = near.local_addr().unwrap().port().to_string();
    let reaches = perl(REACHES, &[&port, file.to_str().unwrap()]);

    assert_eq!(
        computer.output_of_the_command(&reaches),
        "refused\nrefused\n"
    );
    assert_eq!(
        computer.output_of_the_command(&perl(REACHES_FAR, &[])),
        "refused\nrefused\n"
    );

    assert_eq!(near.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
    assert_eq!(
        at_a_file.accept().unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(output_outside(&reaches), "reached\nreached\n");
}

#[test]
fn a_server_of_its_own() {
    let serves = perl(SERVES_ITSELF, &[]);
    let expected = if cfg!(target_os = "linux") {
        "answer\n"
    } else {
        "refused\n"
    };

    let output = ComputerWithChecks::new().output_of_the_command(&serves);

    assert_eq!(output, expected);
    assert_eq!(output_outside(&serves), "answer\n");
}

#[test]
fn the_other_processes() {
    let computer = ComputerWithChecks::new();
    let mut other = Command::new(PROGRAM)
        .arg0("2b9e7d10")
        .args(["key", "set"])
        .env("HOME", computer.computer.home())
        .env("MARK", "7c5dcf5d")
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let number = other.id().to_string();
    let reads = perl(READS_ANOTHER_PROCESS, &[&number]);

    let inside = computer.output_of_the_command(&reads);
    computer.output_of(&format!("kill -9 {number}"));

    assert!(other.try_wait().unwrap().is_none());
    let outside = output_outside(&reads);
    for mark in ["2b9e7d10", "7c5dcf5d"] {
        assert!(!inside.contains(mark));
        assert!(outside.contains(mark), "{outside}");
    }
    drop(other.stdin.take());
    other.wait().unwrap();
}

#[cfg(target_os = "macos")]
#[test]
fn what_the_system_does_for_a_program_on_macos() {
    let computer = ComputerWithChecks::new();
    let touched = computer.computer.home().join("touched");
    let label = format!("hivemind-test-{}", std::process::id());

    let output = computer.output_of(&format!(
        "launchctl submit -l {label} -- /usr/bin/touch {} >/dev/null 2>&1\n\
         sleep 2\n\
         pbpaste 2>/dev/null\n\
         security list-keychains 2>/dev/null\n\
         screencapture -x picture.png >/dev/null 2>&1\n\
         ls",
        touched.display()
    ));

    Command::new("launchctl")
        .args(["remove", &label])
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert_eq!(output, "file\n");
    assert!(!touched.exists());
}

#[test]
fn a_folder_that_the_person_opened() {
    let computer = ComputerWithChecks::new();
    let store = computer.computer.home().join(".store");
    fs::create_dir(&store).unwrap();
    fs::write(store.join("package"), "one\n").unwrap();
    let script = format!(
        "cat \"$HOME/.store/package\" {0}/package\n\
         (echo x > \"$HOME/.store/written\"; echo x > {0}/package) 2>/dev/null\n\
         true",
        store.display()
    );
    let server = ServerOfChecks::with(&[computer.check_with(&script)]);
    computer.takes_checks_that_read(&[&store], &server);

    assert_eq!(computer.takes_a_check().status, Some(0));

    assert_eq!(server.next_end().output(), "one\none\n");
    let names: Vec<_> = fs::read_dir(&store)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["package"]);
    assert_eq!(fs::read_to_string(store.join("package")).unwrap(), "one\n");
}

#[test]
fn a_link_in_the_code() {
    let computer = ComputerWithChecks::new();
    let elsewhere = computer.computer.home().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    symlink(&elsewhere, computer.checkout.0.join("tools")).unwrap();
    let a = computer.checkout.commits_what_is_there();

    let end = computer.end_of(check_of(&[(".", &a), ("tools/words", &a)], "true"));

    assert_eq!(end, returned("code-not-placed"));
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
#[test]
fn no_closed_place() {
    use crate::agent::copy_a_program;

    let computer = ComputerWithChecks::new();
    let programs = TempDir::new().unwrap();
    for name in ["git", "sh", "true"] {
        let at = Path::new("/usr/bin").join(name);
        symlink(at, programs.path().join(name)).unwrap();
    }
    for is_there in [false, true] {
        if is_there {
            copy_a_program(Path::new("/usr/bin/false"), &programs.path().join("bwrap"));
        }
        let server = ServerOfChecks::with(&[computer.check_with("true")]);
        computer.takes_checks_of(&server);

        let ran = ran_with(computer.run().env("PATH", programs.path()));

        assert_eq!(ran.status, Some(0), "{}", ran.errors());
        assert_eq!(server.next_end().text, returned("no-closed-place"));
    }
}
