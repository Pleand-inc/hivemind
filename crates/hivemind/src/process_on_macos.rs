use std::ffi::OsString;
use std::path::Path;

use libproc::bsd_info::BSDInfo;
use libproc::proc_pid::pidinfo;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::closed_place::home_in;
use crate::process::{Process, variable_that_names_the_home};

const MICROSECONDS_OF_A_SECOND: u64 = 1_000_000;

fn information_on(number: u32) -> Option<BSDInfo> {
    pidinfo(i32::try_from(number).ok()?, 0).ok()
}

#[must_use]
pub fn process_with(number: u32) -> Option<Process> {
    information_on(number).map(|info| Process {
        number,
        began: info.pbi_start_tvsec * MICROSECONDS_OF_A_SECOND + info.pbi_start_tvusec,
        boot: None,
    })
}

#[must_use]
pub fn parent_of(number: u32) -> Option<u32> {
    information_on(number).map(|info| info.pbi_ppid)
}

#[must_use]
pub fn arguments_of(number: u32) -> Option<Vec<OsString>> {
    let process = Pid::from_u32(number);
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[process]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    system
        .process(process)
        .map(|process| process.cmd().to_vec())
        .filter(|arguments| !arguments.is_empty())
}

#[must_use]
pub fn processes_of_the_place(place: &Path) -> Vec<i32> {
    let Ok(mut system) = System::new() else {
        return Vec::new();
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_environ(UpdateKind::Always)
            .with_cwd(UpdateKind::Always),
    );
    let variable = variable_that_names_the_home(&home_in(place));
    system
        .processes()
        .values()
        .filter(|process| {
            process.environ().contains(&variable)
                || process
                    .cwd()
                    .is_some_and(|folder| folder.starts_with(place))
        })
        .filter_map(|process| i32::try_from(process.pid().as_u32()).ok())
        .collect()
}

#[must_use]
pub fn load_of_the_last_minute() -> Option<f64> {
    System::load_average().ok().map(|load| load.one)
}
