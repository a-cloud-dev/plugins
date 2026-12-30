use std::collections::BTreeMap;

use crate::facts::Class;

const NEAR: f32 = 0.35;
const SAME: f32 = 0.5;
const OTHER: f32 = 0.3;
const ASKED: usize = 5;
const KIN: f32 = 0.2;
const SHARE: f32 = 0.6;

#[derive(Default)]
pub struct Paper {
    pub id: i64,
    pub traits: Vec<u32>,
    pub sender: Option<String>,
    pub class: Option<Class>,
}

#[derive(Default)]
pub struct Lesson {
    pub paper: Paper,
    pub sender: Option<Option<i64>>,
    pub kind: Option<Option<i64>>,
    pub tags: Option<Vec<i64>>,
}

pub struct Memory {
    lessons: Vec<Lesson>,
    places: BTreeMap<u32, Vec<usize>>,
    lengths: Vec<f32>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Guess {
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub tags: Vec<i64>,
}

fn alike<T: PartialEq>(near: f32, one: Option<&T>, other: Option<&T>) -> f32 {
    match (one, other) {
        (Some(one), Some(other)) if one == other => near + SAME,
        (Some(_), Some(_)) => near * OTHER,
        _ => near,
    }
}

fn nearest<T>(mut near: Vec<(f32, T)>) -> Vec<(f32, T)> {
    near.retain(|(near, _)| *near >= NEAR);
    near.sort_by(|one, other| other.0.total_cmp(&one.0));
    near.truncate(ASKED);
    near
}

fn vote(near: Vec<(f32, Option<i64>)>) -> Option<i64> {
    let near = nearest(near);
    let all: f32 = near.iter().map(|(near, _)| near).sum();
    let mut votes: BTreeMap<Option<i64>, f32> = BTreeMap::new();
    for (near, value) in near {
        *votes.entry(value).or_default() += near;
    }
    let (value, most) = votes
        .into_iter()
        .max_by(|one, other| one.1.total_cmp(&other.1))?;
    (most >= all * SHARE).then_some(value)?
}

impl Memory {
    pub fn of(lessons: Vec<Lesson>) -> Self {
        let mut places: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (at, lesson) in lessons.iter().enumerate() {
            for one in &lesson.paper.traits {
                places.entry(*one).or_default().push(at);
            }
        }
        let mut memory = Self {
            lessons,
            places,
            lengths: Vec::new(),
        };
        memory.lengths = memory
            .lessons
            .iter()
            .map(|lesson| memory.length(&lesson.paper.traits))
            .collect();
        memory
    }

    fn weight(&self, one: u32) -> f32 {
        let held = self.places.get(&one).map_or(0, Vec::len);
        let share = (1 + self.lessons.len()) as f32 / (1 + held) as f32;
        (1.0 + share.ln()).powi(2)
    }

    fn length(&self, traits: &[u32]) -> f32 {
        let sum: f32 = traits.iter().map(|one| self.weight(*one)).sum();
        sum.sqrt().max(1.0)
    }

    fn near(&self, paper: &Paper) -> Vec<f32> {
        let mut near = vec![0.0; self.lessons.len()];
        for one in &paper.traits {
            let weight = self.weight(*one);
            for at in self.places.get(one).into_iter().flatten() {
                near[*at] += weight;
            }
        }
        let length = self.length(&paper.traits);
        for (at, near) in near.iter_mut().enumerate() {
            *near /= length * self.lengths[at];
            if self.lessons[at].paper.id == paper.id {
                *near = 0.0;
            }
        }
        near
    }

    pub fn guess(&self, paper: &Paper) -> Guess {
        let near = self.near(paper);
        let others = || {
            let lessons = self.lessons.iter().zip(&near);
            lessons.filter(|(lesson, _)| lesson.paper.id != paper.id)
        };
        let senders = others().filter_map(|(lesson, near)| {
            let near = alike(*near, paper.sender.as_ref(), lesson.paper.sender.as_ref());
            Some((near, lesson.sender?))
        });
        let kinds = others().filter_map(|(lesson, near)| {
            let is_known = paper.sender.is_some() && paper.sender == lesson.paper.sender;
            let near = alike(*near, paper.class.as_ref(), lesson.paper.class.as_ref());
            let near = if is_known || near >= SAME + KIN || paper.class.is_none() {
                near
            } else {
                0.0
            };
            Some((near, lesson.kind?))
        });
        let tagged = nearest(
            others()
                .filter_map(|(lesson, near)| Some((*near, lesson.tags.as_ref()?)))
                .collect(),
        );
        let all: f32 = tagged.iter().map(|(near, _)| near).sum();
        let mut tags: BTreeMap<i64, f32> = BTreeMap::new();
        for (near, one) in &tagged {
            for tag in *one {
                *tags.entry(*tag).or_default() += near;
            }
        }
        tags.retain(|_, near| *near >= all * SHARE);
        Guess {
            sender: vote(senders.collect()),
            kind: vote(kinds.collect()),
            tags: tags.into_keys().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Class, Guess, Lesson, Memory, Paper};

    fn paper(id: i64, traits: &[u32], class: Option<Class>) -> Paper {
        Paper {
            id,
            traits: traits.to_vec(),
            sender: None,
            class,
        }
    }

    fn lesson(paper: Paper, (sender, kind, tags): (i64, i64, &[i64])) -> Lesson {
        Lesson {
            paper,
            sender: Some(Some(sender)),
            kind: Some(Some(kind)),
            tags: Some(tags.to_vec()),
        }
    }

    #[test]
    fn one_corrected_letter_is_enough_for_the_next_of_the_same_kind() {
        let memory = Memory::of(vec![
            lesson(paper(1, &[1, 2, 3, 4, 5, 6], None), (7, 8, &[9])),
            lesson(paper(2, &[11, 12, 13, 14, 15, 1], None), (17, 18, &[])),
        ]);
        let guess = memory.guess(&paper(3, &[1, 2, 3, 4, 5, 20], None));
        let wanted = Guess {
            sender: Some(7),
            kind: Some(8),
            tags: vec![9],
        };
        assert_eq!(guess, wanted);
    }

    #[test]
    fn what_looks_like_nothing_known_gets_no_guess() {
        let memory = Memory::of(vec![lesson(paper(1, &[1, 2, 3, 4], None), (7, 8, &[9]))]);
        assert_eq!(
            memory.guess(&paper(2, &[1, 30, 31, 32, 33, 34], None)),
            Guess::default()
        );
        assert_eq!(
            memory.guess(&paper(1, &[1, 2, 3, 4], None)),
            Guess::default()
        );
        assert_eq!(
            Memory::of(Vec::new()).guess(&paper(2, &[1], None)),
            Guess::default()
        );
    }

    #[test]
    fn a_reminder_of_a_known_sender_is_not_called_an_invoice() {
        let memory = Memory::of(vec![
            lesson(
                paper(1, &[1, 2, 3, 4, 5], Some(Class::Invoice)),
                (7, 8, &[]),
            ),
            lesson(
                paper(2, &[41, 42, 43, 44], Some(Class::Reminder)),
                (17, 18, &[]),
            ),
        ]);
        let guess = memory.guess(&paper(3, &[1, 2, 3, 4, 5], Some(Class::Reminder)));
        assert_eq!((guess.sender, guess.kind), (Some(7), None));
    }

    #[test]
    fn one_corrected_kind_does_not_change_the_letters_of_everybody_else() {
        let read = |id, traits: &[u32], sender: &str| Paper {
            sender: Some(sender.to_owned()),
            ..paper(id, traits, Some(Class::Invoice))
        };
        let memory = Memory::of(vec![lesson(read(1, &[1, 2, 3, 4], "a"), (7, 8, &[]))]);
        assert_eq!(memory.guess(&read(2, &[30, 31, 32, 33], "b")).kind, None);
        assert_eq!(memory.guess(&read(3, &[1, 31, 32, 33], "a")).kind, Some(8));
    }
}
