use std::time::{Duration, Instant, SystemTime};

use http::StatusCode;

use crate::cleared_sessions::Note;
use crate::identifier::Identifier;
use crate::notice_for_a_person::Cause;
use crate::one_line::as_a_sentence;
use crate::record_of_works::{Works, works_told_after_a_following, works_told_to};
use crate::reminder::{
    PassedOn, line_on_works_that_passed_on, line_on_works_that_stayed, line_without_a_note,
};
use crate::requests::{Failure, LONGEST_WAIT_OF_A_HOOK, Server};

const NOT_EACH_PLACE: &str = "The server could not read each place.";

pub struct ReadWorks {
    pub works: Works,
    pub read_at: SystemTime,
}

pub struct Followed {
    pub line: String,
    pub settled: Vec<Note>,
    works: Option<ReadWorks>,
    time_left: Duration,
}

fn how_far_they_passed_on(cause: &Failure) -> PassedOn {
    if matches!(
        cause,
        Failure::AnotherStatus(StatusCode::NOT_FOUND | StatusCode::CONFLICT)
    ) {
        PassedOn::No
    } else {
        PassedOn::NotKnown
    }
}

const fn is_refused(cause: &Failure) -> bool {
    matches!(cause, Failure::AnotherStatus(StatusCode::CONFLICT))
}

impl Followed {
    #[must_use]
    pub const fn that_sent_nothing(line: String) -> Self {
        Self {
            line,
            settled: Vec::new(),
            works: None,
            time_left: LONGEST_WAIT_OF_A_HOOK,
        }
    }

    #[must_use]
    pub fn by(later: &Identifier, notes: Vec<Note>, server: Result<&mut Server, &Cause>) -> Self {
        let earlier: Vec<_> = notes.iter().map(|note| &note.session).collect();
        if earlier.is_empty() {
            return Self::that_sent_nothing(line_without_a_note());
        }
        let server = match server {
            Ok(server) => server,
            Err(cause) => {
                let cause = as_a_sentence(cause);
                return Self::that_sent_nothing(line_on_works_that_stayed(
                    &earlier,
                    PassedOn::No,
                    &cause,
                ));
            }
        };
        let began = Instant::now();
        let read_at = SystemTime::now();
        let answer = works_told_after_a_following(later, &earlier, server);
        let time_left = LONGEST_WAIT_OF_A_HOOK.saturating_sub(began.elapsed());
        let (line, is_settled, works) = match answer {
            Ok(works) if !works.are_those_of_each_place() => (
                line_on_works_that_stayed(&earlier, PassedOn::NotKnown, NOT_EACH_PLACE),
                false,
                Some(works),
            ),
            Ok(works) if works.yours.is_empty() => (String::new(), true, Some(works)),
            Ok(works) => (line_on_works_that_passed_on(&earlier), true, Some(works)),
            Err(cause) => (
                line_on_works_that_stayed(
                    &earlier,
                    how_far_they_passed_on(&cause),
                    &as_a_sentence(&cause),
                ),
                is_refused(&cause),
                None,
            ),
        };
        Self {
            line,
            settled: if is_settled { notes } else { Vec::new() },
            works: works.map(|works| ReadWorks { works, read_at }),
            time_left,
        }
    }

    pub fn works_of(
        &mut self,
        session: &Identifier,
        server: &mut Server,
    ) -> Result<ReadWorks, Failure> {
        if let Some(read) = self.works.take() {
            return Ok(read);
        }
        let no_answer = || Failure::NoAnswerWithin(LONGEST_WAIT_OF_A_HOOK);
        if self.time_left.is_zero() {
            return Err(no_answer());
        }
        let read_at = SystemTime::now();
        works_told_to(Some(session), server, self.time_left)
            .map(|works| ReadWorks { works, read_at })
            .map_err(|cause| {
                if matches!(cause, Failure::NoAnswerWithin(_)) {
                    no_answer()
                } else {
                    cause
                }
            })
    }
}
