use std::thread;
use std::time::Duration;

use crate::process::Process;

const TIME_BETWEEN_LOOKS: Duration = Duration::from_secs(10);
const LOOKS_WITHOUT_THE_PROCESS_WHEN_IT_IS_GONE: u64 = 3;

pub fn until_it_is_gone(process: &Process) {
    let mut looks_without_the_process = 0;
    loop {
        if process.is_there() {
            looks_without_the_process = 0;
        } else {
            looks_without_the_process += 1;
        }
        if looks_without_the_process >= LOOKS_WITHOUT_THE_PROCESS_WHEN_IT_IS_GONE {
            return;
        }
        thread::sleep(TIME_BETWEEN_LOOKS);
    }
}
