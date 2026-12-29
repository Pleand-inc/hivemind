use std::fmt;

use serde::{Deserialize, Serialize};

use crate::requests::{End, SessionStep};

#[derive(Debug)]
pub struct StepAfterTheEnd;

#[derive(Debug)]
pub enum Keeping {
    New,
    Waits,
    ToldBefore,
    EndedBefore(End),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct KeptStep {
    #[serde(flatten)]
    step: SessionStep,
    told: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(try_from = "Vec<KeptStep>")]
pub struct Steps(Vec<KeptStep>);

impl fmt::Display for StepAfterTheEnd {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a step stands after the end of the work")
    }
}

impl TryFrom<Vec<KeptStep>> for Steps {
    type Error = StepAfterTheEnd;

    fn try_from(kept: Vec<KeptStep>) -> Result<Self, StepAfterTheEnd> {
        let ends_before_the_last_step = kept
            .iter()
            .rev()
            .skip(1)
            .any(|earlier| earlier.step.end().is_some());
        if ends_before_the_last_step {
            Err(StepAfterTheEnd)
        } else {
            Ok(Self(kept))
        }
    }
}

impl Steps {
    #[must_use]
    pub fn end(&self) -> Option<End> {
        self.0.last()?.step.end()
    }

    #[must_use]
    pub fn hold_an_end_of_the_work(&self) -> bool {
        self.end().is_some()
    }

    #[must_use]
    pub fn hold_an_end_of_the_session(&self) -> bool {
        self.hold_an_end_of_the_work()
            || self
                .0
                .iter()
                .any(|kept| kept.step == SessionStep::SessionEnded)
    }

    pub fn keep(&mut self, step: &SessionStep) -> Keeping {
        if let Some(kept) = self.0.iter().find(|kept| kept.step == *step) {
            return if kept.told {
                Keeping::ToldBefore
            } else {
                Keeping::Waits
            };
        }
        if let Some(end) = self.end() {
            return Keeping::EndedBefore(end);
        }
        self.0.push(KeptStep {
            step: step.clone(),
            told: false,
        });
        Keeping::New
    }

    #[must_use]
    pub fn first_that_waits(&self) -> Option<&SessionStep> {
        self.0.iter().find(|kept| !kept.told).map(|kept| &kept.step)
    }

    pub fn count_the_first_that_waits_as_told(&mut self) {
        if let Some(kept) = self.0.iter_mut().find(|kept| !kept.told) {
            kept.told = true;
        }
    }

    pub fn count_each_as_waiting(&mut self) {
        for kept in &mut self.0 {
            kept.told = false;
        }
    }

    #[must_use]
    pub fn have_told(&self, step: &SessionStep) -> bool {
        self.0.iter().any(|kept| kept.told && kept.step == *step)
    }
}
