//! The constellation of one topic: which ideas are lit and what can be done next.
//!
//! An idea is lit once it was answered right with no help. It never goes dark:
//! a later mistake or a due review changes nothing here but the review mark.

use crate::store::ConceptLight;
use crate::tutor::REVIEW_CAP;
/// How many lit ideas a challenge combines, the newest ones.
const CHALLENGE_IDEAS: usize = 3;

/// One lit idea.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Star {
    pub name: String,
    /// A review is due.
    pub due: bool,
    /// Lit during the session that just ended.
    pub fresh: bool,
}

/// A topic as a sky. Holds only what the database knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sky {
    pub topic: String,
    /// Lit ideas, in the order they were lit.
    pub stars: Vec<Star>,
    /// A known idea that is not lit yet.
    pub next: Option<String>,
    /// Ideas with a review due, lit or not, soonest first.
    pub due: Vec<String>,
    /// Whether the session that just ended recorded any answer.
    pub practiced: bool,
}

/// What the learner chose to do with the sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mission {
    NewIdea,
    Review,
    Challenge,
}

impl Sky {
    /// `since` is the last attempt recorded before the session, if one just ran.
    pub fn read(
        topic: &str,
        concepts: &[ConceptLight],
        now: i64,
        since: Option<i64>,
        practiced: bool,
    ) -> Sky {
        let is_due = |c: &ConceptLight| c.due_at.is_some_and(|at| at <= now);
        let mut lit: Vec<&ConceptLight> = concepts.iter().filter(|c| c.lit_by.is_some()).collect();
        lit.sort_by_key(|c| c.lit_by);
        let stars = lit
            .into_iter()
            .map(|c| Star {
                name: c.name.clone(),
                due: is_due(c),
                fresh: since.is_some_and(|since| c.lit_by.is_some_and(|by| by > since)),
            })
            .collect();
        let mut due: Vec<&ConceptLight> = concepts.iter().filter(|c| is_due(c)).collect();
        due.sort_by_key(|c| (c.due_at, c.id));
        due.truncate(REVIEW_CAP);
        Sky {
            topic: topic.to_owned(),
            stars,
            next: concepts
                .iter()
                .filter(|c| c.lit_by.is_none())
                .min_by_key(|c| c.id)
                .map(|c| c.name.clone()),
            due: due.into_iter().map(|c| c.name.clone()).collect(),
            practiced,
        }
    }

    /// The missions that make sense now.
    pub fn missions(&self) -> Vec<Mission> {
        let mut missions = vec![Mission::NewIdea];
        if !self.due.is_empty() {
            missions.push(Mission::Review);
        }
        if self.stars.len() >= 2 {
            missions.push(Mission::Challenge);
        }
        missions
    }

    /// The ideas a challenge puts together.
    pub fn challenge(&self) -> Vec<&str> {
        let from = self.stars.len().saturating_sub(CHALLENGE_IDEAS);
        self.stars[from..].iter().map(|s| s.name.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn concept(id: i64, lit_by: Option<i64>, due_at: Option<i64>) -> ConceptLight {
        ConceptLight {
            id,
            name: format!("c{id}"),
            due_at,
            lit_by,
        }
    }

    #[test]
    fn stars_follow_the_order_they_were_lit_and_stay_lit_when_due() {
        let all = [
            concept(1, Some(9), Some(50)),
            concept(2, None, Some(10)),
            concept(3, Some(4), None),
        ];
        let sky = Sky::read("t", &all, 100, Some(5), true);
        let names: Vec<_> = sky
            .stars
            .iter()
            .map(|s| (&*s.name, s.due, s.fresh))
            .collect();
        assert_eq!(names, [("c3", false, false), ("c1", true, true)]);
        assert_eq!(sky.next.as_deref(), Some("c2"));
        assert_eq!(sky.due, ["c2", "c1"]);
    }

    #[test]
    fn missions_depend_on_what_is_there() {
        let none = Sky::read("t", &[], 0, None, false);
        assert_eq!(none.missions(), [Mission::NewIdea]);
        assert_eq!(none.next, None);
        let one = Sky::read("t", &[concept(1, Some(1), Some(5))], 1, None, false);
        assert_eq!(one.missions(), [Mission::NewIdea], "not due yet");
        let two = [concept(1, Some(1), Some(5)), concept(2, Some(2), None)];
        let two = Sky::read("t", &two, 9, None, false);
        assert_eq!(
            two.missions(),
            [Mission::NewIdea, Mission::Review, Mission::Challenge]
        );
        assert_eq!(two.challenge(), ["c1", "c2"]);
    }
}
