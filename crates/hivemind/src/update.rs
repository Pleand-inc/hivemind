use std::fmt;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

const RELEASES: &str = "https://github.com/Pleand-inc/hivemind/releases";
const CARRIED_SCRIPT: &str = include_str!("../../../release/install.sh");
const WHERE_THE_VERSION_BELONGS: &str = "@VERSION@";
const VERSIONS: &str = ".local/share/hivemind/versions";
const LAST_WITHOUT_AN_ARCHIVE_FOR_MACOS: Version = Version([0, 4, 0]);
const SHELL: &str = "/bin/sh";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u64; 3]);

#[derive(Debug)]
pub enum Failure {
    CurlNotRun { address: String, cause: io::Error },
    DownloadFailed { address: String, status: ExitStatus },
    NoArchiveForMacos(Version),
    ShellNotRun(io::Error),
    ToldByTheScript,
    ScriptStopped(ExitStatus),
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self([major, minor, patch]) = self;
        write!(formatter, "{major}.{minor}.{patch}")
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CurlNotRun { address, cause } => write!(
                formatter,
                "The download of {address} failed, because curl could not be run: {cause}"
            ),
            Self::DownloadFailed { address, status } => write!(
                formatter,
                "The download of {address} failed: curl ended with {status}"
            ),
            Self::NoArchiveForMacos(version) => write!(
                formatter,
                "hivemind {version} was not installed: the releases up to {LAST_WITHOUT_AN_ARCHIVE_FOR_MACOS} have no file for macOS that hivemind update can install"
            ),
            Self::ShellNotRun(cause) => {
                write!(formatter, "The install script could not be run: {cause}")
            }
            Self::ToldByTheScript => {
                formatter.write_str("The install script told what it could not do")
            }
            Self::ScriptStopped(status) => {
                write!(formatter, "The install script was stopped: {status}")
            }
        }
    }
}

fn number_in(digits: &str) -> Option<u64> {
    digits
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| digits.parse().ok())
        .flatten()
}

impl Version {
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        let mut numbers = word.split('.').map(number_in);
        let version = Self([numbers.next()??, numbers.next()??, numbers.next()??]);
        numbers.next().is_none().then_some(version)
    }

    fn has_no_file_for_this_system(self) -> bool {
        cfg!(target_os = "macos") && self <= LAST_WITHOUT_AN_ARCHIVE_FOR_MACOS
    }

    fn is_on_the_computer(self, home: &Path) -> bool {
        home.join(VERSIONS).join(self.to_string()).is_dir()
    }
}

fn script_below(folder: &str) -> Result<Vec<u8>, Failure> {
    let address = format!("{RELEASES}/{folder}/install.sh");
    let downloaded = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--retry", "3"])
        .arg(&address)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output();
    match downloaded {
        Ok(downloaded) if downloaded.status.success() => Ok(downloaded.stdout),
        Ok(downloaded) => Err(Failure::DownloadFailed {
            address,
            status: downloaded.status,
        }),
        Err(cause) => Err(Failure::CurlNotRun { address, cause }),
    }
}

fn script_for(version: Version, home: &Path) -> Result<Vec<u8>, Failure> {
    if version.has_no_file_for_this_system() {
        Err(Failure::NoArchiveForMacos(version))
    } else if version.is_on_the_computer(home) {
        Ok(CARRIED_SCRIPT
            .replace(WHERE_THE_VERSION_BELONGS, &version.to_string())
            .into_bytes())
    } else {
        script_below(&format!("download/v{version}"))
    }
}

fn run_the_script(text: &[u8]) -> Result<(), Failure> {
    let mut shell = Command::new(SHELL)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(Failure::ShellNotRun)?;
    let handed_over = shell
        .stdin
        .take()
        .map_or(Ok(()), |mut input| input.write_all(text));
    let status = shell.wait().map_err(Failure::ShellNotRun)?;
    if let Err(cause) = handed_over
        && cause.kind() != ErrorKind::BrokenPipe
    {
        return Err(Failure::ShellNotRun(cause));
    }
    match status.code() {
        Some(0) => Ok(()),
        Some(_) => Err(Failure::ToldByTheScript),
        None => Err(Failure::ScriptStopped(status)),
    }
}

pub fn to(version: Option<Version>, home: &Path) -> Result<(), Failure> {
    let script = version.map_or_else(
        || script_below("latest/download"),
        |version| script_for(version, home),
    )?;
    run_the_script(&script)
}
