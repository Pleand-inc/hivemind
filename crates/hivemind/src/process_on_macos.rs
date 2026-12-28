use libproc::bsd_info::BSDInfo;
use libproc::proc_pid::pidinfo;

use crate::process::Process;

const MICROSECONDS_OF_A_SECOND: u64 = 1_000_000;

#[must_use]
pub fn process_with(number: u32) -> Option<Process> {
    let info = pidinfo::<BSDInfo>(i32::try_from(number).ok()?, 0).ok()?;
    Some(Process {
        number,
        began: info.pbi_start_tvsec * MICROSECONDS_OF_A_SECOND + info.pbi_start_tvusec,
        boot: None,
    })
}
