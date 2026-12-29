use std::path::PathBuf;

use crate::accompanied_session::AccompaniedSession;
use crate::last_round::{LastRound, Met, Outcome};
use crate::moment::Moment;
use crate::own_folder::OwnFolder;
use crate::record;
use crate::take::{self, LockOfTheRun, Notice, Run, Taking, UntakenStep};
use crate::waiting_steps;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    GoesOn,
    IsOfTheSessionOfAWork,
    IsNoLongerWanted,
}

pub struct Rounds {
    pub own: OwnFolder,
    pub session: AccompaniedSession,
    pub hivemind: PathBuf,
}

const fn outcome_of_a_record(cause: &record::Failure) -> Outcome {
    match cause {
        record::Failure::NotPutIntoJson(_) | record::Failure::NotKept(_) => {
            Outcome::FailedOnTheComputer
        }
        record::Failure::NotListed(_)
        | record::Failure::NotHere(_)
        | record::Failure::NotRead(..)
        | record::Failure::AnotherForm(..)
        | record::Failure::OfAnotherWork(_) => Outcome::DidNotFail,
    }
}

const fn outcome_of_a_step(step: &UntakenStep) -> Outcome {
    match step {
        UntakenStep::Waits(_, waiting_steps::Failure::NotTaken(_)) => Outcome::FailedAtTheServer,
        UntakenStep::Waits(_, waiting_steps::Failure::AnswerNotKept(cause)) => {
            outcome_of_a_record(cause)
        }
        UntakenStep::WorkOfAnotherComputer(_) => Outcome::DidNotFail,
    }
}

const fn outcome_of_a_notice(notice: &Notice) -> Outcome {
    match notice {
        Notice::Untaken(step) => outcome_of_a_step(step),
        Notice::NoWork | Notice::EnoughAtWork(_) | Notice::Unread(_) | Notice::Unwatched(_) => {
            Outcome::DidNotFail
        }
    }
}

const fn outcome_of_a_failure(cause: &take::Failure) -> Outcome {
    match cause {
        take::Failure::NoSession(..) => Outcome::FailedOnTheComputer,
        take::Failure::NoWorkRead(_) => Outcome::FailedAtTheServer,
        take::Failure::Record(cause) => outcome_of_a_record(cause),
        take::Failure::Untaken(step) => outcome_of_a_step(step),
        take::Failure::Settings(_)
        | take::Failure::TakingIsOff(_)
        | take::Failure::FolderNotRead(..)
        | take::Failure::NoFolder(_)
        | take::Failure::Key(_)
        | take::Failure::NotLocked(_)
        | take::Failure::AnotherRunIsAtWork
        | take::Failure::AStepIsBeingTold
        | take::Failure::StartedBefore(_)
        | take::Failure::Unwatched(_) => Outcome::DidNotFail,
    }
}

fn met_by(run: &Run) -> Met {
    let started = run.started.iter().map(|id| id.text().to_owned());
    let notices = run.notices.iter().map(ToString::to_string);
    let end = run.end.as_ref().err().map(ToString::to_string);
    let texts: Vec<_> = started.chain(notices).chain(end).collect();
    let of_the_notices = run.notices.iter().map(outcome_of_a_notice).max();
    let of_the_end = run.end.as_ref().err().map(outcome_of_a_failure);
    Met {
        outcome: of_the_notices
            .max(of_the_end)
            .unwrap_or(Outcome::DidNotFail),
        seconds_named_by_the_server: run.seconds_of_the_pause_named_last,
        text: texts.join(" "),
    }
}

fn ended_after(began: LastRound, taking: Taking, now: &impl Fn() -> Moment) -> LastRound {
    let met = met_by(&taking.run_unless_enough_sessions_are_at_work());
    began.that_ended_at(now().by_the_day, met)
}

impl Rounds {
    fn taking_with_the_program(&self, lock: &LockOfTheRun) -> Result<Taking, Met> {
        if self.hivemind.is_file() {
            lock.taking(self.hivemind.clone())
                .map_err(|cause| met_by(&Run::refused(cause)))
        } else {
            Err(Met {
                outcome: Outcome::DidNotFail,
                seconds_named_by_the_server: None,
                text: format!(
                    "No work is taken while the program is gone from {}.",
                    self.hivemind.display()
                ),
            })
        }
    }

    fn look_while_no_run_is_at_work(&self, lock: &LockOfTheRun, now: &impl Fn() -> Moment) -> Look {
        let last = LastRound::on_this_computer(&self.own);
        if !last.is_over_at(now().by_the_day) {
            return Look::GoesOn;
        }
        if lock.finds_a_work_whose_session_is(&self.session.process) {
            return Look::IsOfTheSessionOfAWork;
        }
        let ended = match self.taking_with_the_program(lock) {
            Ok(taking) if taking.finds_a_work_whose_session_is(&self.session.process) => {
                return Look::IsOfTheSessionOfAWork;
            }
            Ok(_) if !self.session.goes_on() => return Look::IsNoLongerWanted,
            Ok(taking) => {
                let began = last.followed_by_one_that_began_at(now().by_the_day);
                if began.write(&self.own).is_err() {
                    return Look::GoesOn;
                }
                ended_after(began, taking, now)
            }
            Err(met) => last.that_ended_at(now().by_the_day, met),
        };
        match ended.write(&self.own) {
            Ok(()) | Err(_) => Look::GoesOn,
        }
    }

    pub fn look(&self, now: &impl Fn() -> Moment) -> Look {
        if !LastRound::on_this_computer(&self.own).is_over_at(now().by_the_day) {
            return Look::GoesOn;
        }
        LockOfTheRun::on_this_computer(self.own.clone()).map_or(Look::GoesOn, |lock| {
            self.look_while_no_run_is_at_work(&lock, now)
        })
    }
}
