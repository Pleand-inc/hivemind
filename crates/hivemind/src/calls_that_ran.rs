use std::collections::HashSet;

use crate::identifier::Identifier;
use crate::kept_questions::{KeptQuestion, State};

pub struct CallThatRan {
    pub id: String,
    pub digest: String,
    pub at: u64,
}

pub struct EqualQuestion {
    pub id: Identifier,
    pub kept: KeptQuestion,
    pub has_its_hook: bool,
}

impl EqualQuestion {
    fn waits_for_a_call_as(&self, state: State) -> bool {
        self.kept.state == state && self.kept.calls.is_empty()
    }

    fn with_the_call(mut self, call: &str) -> Self {
        self.kept.calls.push(call.to_owned());
        self
    }
}

fn place_of_the_answered_one(equal: &[EqualQuestion]) -> Option<usize> {
    let one_that_waits_for_a_call_as = |state| {
        equal
            .iter()
            .position(|question| question.waits_for_a_call_as(state))
    };
    let one_is_open = equal
        .iter()
        .any(|question| question.kept.state == State::Open && question.has_its_hook);
    one_that_waits_for_a_call_as(State::Allowed).or_else(|| {
        if one_is_open {
            None
        } else {
            one_that_waits_for_a_call_as(State::Denied)
        }
    })
}

fn counted_for_all_without_an_answer(call: &str, equal: Vec<EqualQuestion>) -> Vec<EqualQuestion> {
    let mut without_an_answer = equal;
    without_an_answer.retain(|question| question.kept.state == State::Open);
    let calls: HashSet<String> = without_an_answer
        .iter()
        .flat_map(|question| question.kept.calls.iter().cloned())
        .chain([call.to_owned()])
        .collect();
    let have_all_run = calls.len() >= without_an_answer.len();
    without_an_answer
        .into_iter()
        .map(|question| {
            let mut counted = question.with_the_call(call);
            if have_all_run {
                counted.kept.state = State::Ran;
            }
            counted
        })
        .collect()
}

#[must_use]
pub fn counted_for(call: &str, mut equal: Vec<EqualQuestion>) -> Vec<EqualQuestion> {
    let counted_before = equal
        .iter()
        .any(|question| question.kept.calls.iter().any(|earlier| earlier == call));
    if counted_before {
        return Vec::new();
    }
    if let Some(place) = place_of_the_answered_one(&equal) {
        return vec![equal.swap_remove(place).with_the_call(call)];
    }
    counted_for_all_without_an_answer(call, equal)
}
