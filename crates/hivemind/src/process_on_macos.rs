use std::ffi::OsString;

use libproc::bsd_info::BSDInfo;
use libproc::proc_pid::pidinfo;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::process::Process;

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
pub fn load_of_the_last_minute() -> Option<f64> {
    System::load_average().ok().map(|load| load.one)
}
