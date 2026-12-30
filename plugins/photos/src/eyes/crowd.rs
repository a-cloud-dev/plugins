use std::sync::LazyLock;

pub const LENGTH: usize = 128;
const ALIKE: f32 = 0.4;
const PERHAPS: f32 = 0.32;
const CHILDISH: f32 = 0.4;
const FINE: f32 = 32_767.0;
const CHILD: &str = include_str!("child.txt");

static LEANING: LazyLock<Vec<f32>> =
    LazyLock::new(|| CHILD.lines().filter_map(|line| line.parse().ok()).collect());

#[derive(Clone, Debug, PartialEq)]
pub struct Traits(Vec<f32>);

#[derive(Clone, Debug)]
pub struct Group {
    pub id: i64,
    pub count: i64,
    pub middle: Traits,
}

fn product(one: &[f32], other: &[f32]) -> f32 {
    one.iter().zip(other).map(|(one, other)| one * other).sum()
}

impl Traits {
    pub fn new(numbers: Vec<f32>) -> Option<Self> {
        let is_whole = numbers.len() == LENGTH && numbers.iter().all(|part| part.is_finite());
        is_whole.then_some(Self(numbers))
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let pairs = bytes.as_chunks::<2>().0.iter();
        Self::new(
            pairs
                .map(|pair| f32::from(i16::from_le_bytes(*pair)) / FINE)
                .collect(),
        )
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let fine = self.0.iter().map(|part| (part * FINE) as i16);
        fine.flat_map(i16::to_le_bytes).collect()
    }

    pub fn likeness(&self, other: &Self) -> f32 {
        product(&self.0, &other.0)
    }

    pub fn is_same_in_one_picture(&self, other: &Self, is_in_its_place: bool) -> bool {
        self.likeness(other) >= if is_in_its_place { PERHAPS } else { ALIKE }
    }

    pub fn is_child(&self) -> bool {
        let length = product(&self.0, &self.0).sqrt().max(f32::EPSILON);
        let lean = product(&self.0, &LEANING) / length + LEANING.get(LENGTH).unwrap_or(&0.0);
        1.0 / (1.0 + (-lean).exp()) > CHILDISH
    }

    pub fn middle<'a>(all: impl IntoIterator<Item = (&'a Self, i64)>) -> Option<Self> {
        let mut sum = vec![0.0; LENGTH];
        let mut count = 0.0;
        for (traits, times) in all {
            let times = times as f32;
            count += times;
            for (sum, part) in sum.iter_mut().zip(&traits.0) {
                *sum += part * times;
            }
        }
        Self::new(sum.into_iter().map(|part| part / count).collect())
    }
}

impl Group {
    pub fn is_same(&self, other: &Self) -> bool {
        self.middle.likeness(&other.middle) >= ALIKE
            && !self.middle.is_child()
            && !other.middle.is_child()
    }

    pub fn likeness(&self, other: &Self) -> f32 {
        self.middle.likeness(&other.middle)
    }

    pub fn may_be_same(&self, other: &Self) -> bool {
        self.middle.likeness(&other.middle) >= PERHAPS
    }

    pub fn joined(&self, other: &Self) -> Option<Self> {
        let both = [(&self.middle, self.count), (&other.middle, other.count)];
        Some(Self {
            id: self.id,
            count: self.count + other.count,
            middle: Traits::middle(both)?,
        })
    }

    pub fn nearest<'a>(&self, among: impl IntoIterator<Item = &'a Self>) -> Option<&'a Self> {
        let same = among
            .into_iter()
            .filter(|other| other.id != self.id && self.is_same(other));
        same.max_by(|one, other| {
            let likeness = |group: &Self| self.middle.likeness(&group.middle);
            likeness(one).total_cmp(&likeness(other))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Group, LEANING, LENGTH, Traits};

    fn towards(parts: &[(usize, f32)]) -> Traits {
        let mut numbers = vec![0.0; LENGTH];
        parts.iter().for_each(|(at, part)| numbers[*at] = *part);
        let length = numbers.iter().map(|part| part * part).sum::<f32>().sqrt();
        Traits(numbers.iter().map(|part| part / length).collect())
    }

    fn group(id: i64, middle: Traits) -> Group {
        Group {
            id,
            count: 1,
            middle,
        }
    }

    #[test]
    fn traits_survive_being_kept() {
        let traits = towards(&[(3, 0.6), (77, -0.8)]);

        let again = Traits::from_bytes(&traits.to_bytes());

        assert!(again.is_some_and(|again| (again.likeness(&traits) - 1.0).abs() < 1e-3));
        assert_eq!(Traits::from_bytes(&[1, 2, 3]), None);
    }

    #[test]
    fn a_face_joins_the_most_alike_and_a_stranger_nobody() {
        let grown = LEANING.iter().take(LENGTH).map(|part| -part).collect();
        let middle = Traits(grown);
        let length = middle.likeness(&middle).sqrt();
        let ada = group(
            1,
            Traits(middle.0.iter().map(|part| part / length).collect()),
        );
        let ben = group(2, towards(&[(0, 1.0)]));
        let face = group(0, ada.middle.clone());

        let everyone = [ben, ada];

        assert_eq!(face.nearest(&everyone).map(|found| found.id), Some(1));
        assert!(face.nearest(&everyone[..1]).is_none());
    }

    #[test]
    fn small_children_are_never_joined_by_the_app_itself() {
        let leaning: Vec<f32> = LEANING.iter().take(LENGTH).copied().collect();
        let length = leaning.iter().map(|part| part * part).sum::<f32>().sqrt();
        let child = Traits(leaning.iter().map(|part| part / length).collect());

        let (one, other) = (group(1, child.clone()), group(2, child));

        assert!(!one.is_same(&other));
        assert!(one.may_be_same(&other));
    }
}
