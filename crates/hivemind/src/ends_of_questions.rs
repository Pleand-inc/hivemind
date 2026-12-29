use std::collections::HashMap;

use crate::identifier::Identifier;
use crate::kept_questions::{QuestionsOfAWork, ToldEnd};
use crate::own_folder::OwnFolder;
use crate::requests::QuestionOfAWork;
use crate::tell::server_of_this_computer;

struct EndThatWaits {
    question: Identifier,
    end: ToldEnd,
}

pub struct EndsOfQuestions {
    own: OwnFolder,
    work: Identifier,
    questions: QuestionsOfAWork,
    tried: Vec<Identifier>,
    answered: HashMap<Identifier, ToldEnd>,
    are_held_back: bool,
}

impl EndsOfQuestions {
    #[must_use]
    pub fn in_the_work(work: Identifier, own: OwnFolder) -> Self {
        Self {
            questions: QuestionsOfAWork::on_this_computer(&own, &work),
            own,
            work,
            tried: Vec::new(),
            answered: HashMap::new(),
            are_held_back: false,
        }
    }

    fn end_that_waits_of(&self, id: Identifier) -> Option<EndThatWaits> {
        if self.questions.may_have_its_hook(&id) {
            return None;
        }
        let Ok(question) = self.questions.read(&id) else {
            return None;
        };
        let told = self.answered.get(&id).copied().or(question.told);
        question
            .end_to_tell_after(told)
            .map(|end| EndThatWaits { question: id, end })
    }

    fn first_that_waits(&self) -> Option<EndThatWaits> {
        self.questions
            .ids()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|id| self.end_that_waits_of(id))
            .min_by_key(|waits| self.tried.iter().position(|tried| *tried == waits.question))
    }

    #[must_use]
    pub fn wait(&self) -> bool {
        self.first_that_waits().is_some()
    }

    fn put_behind_the_others(&mut self, question: &Identifier) {
        self.tried.retain(|tried| tried != question);
        self.tried.push(question.clone());
    }

    fn keep_as_answered(&mut self, told: EndThatWaits) {
        match self.questions.write_down_as_told(&told.question, told.end) {
            Ok(()) | Err(_) => {}
        }
        self.answered.insert(told.question, told.end);
    }

    pub fn tell_until_one_is_not_taken(&mut self) {
        while !self.are_held_back {
            let Some(waits) = self.first_that_waits() else {
                return;
            };
            let Ok(mut server) = server_of_this_computer(&self.own) else {
                return;
            };
            self.put_behind_the_others(&waits.question);
            let id = QuestionOfAWork {
                work: self.work.clone(),
                question: waits.question.clone(),
            };
            match server.tell_the_end_of_a_question(&id, waits.end.handed_over()) {
                Ok(()) => self.keep_as_answered(waits),
                Err(_) => self.are_held_back = true,
            }
        }
    }

    pub fn try_again(&mut self) {
        self.are_held_back = false;
        self.tell_until_one_is_not_taken();
    }

    pub fn remove_the_questions(&self) {
        match self.questions.remove_those_whose_hook_ended() {
            Ok(()) | Err(_) => {}
        }
    }
}
