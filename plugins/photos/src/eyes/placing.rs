pub type Point = (f32, f32);

const WIDEST: f32 = 2.5 * 1.4826 * (1.0 + 5.0 / 3.0);
const LEAST: f32 = 0.001;

#[derive(Clone, Copy, Debug)]
pub struct Placing {
    turn: f32,
    lean: f32,
    right: f32,
    down: f32,
}

impl Placing {
    pub fn of(&self, (x, y): Point) -> Point {
        let Self {
            turn,
            lean,
            right,
            down,
        } = self;
        (turn * x - lean * y + right, lean * x + turn * y + down)
    }

    pub fn back(&self) -> Self {
        let size = self.turn * self.turn + self.lean * self.lean;
        let (turn, lean) = (self.turn / size, -self.lean / size);
        Self {
            turn,
            lean,
            right: lean * self.down - turn * self.right,
            down: -lean * self.right - turn * self.down,
        }
    }

    pub fn between(from: &[Point; 5], to: &[Point; 5]) -> Option<Self> {
        let pairs: Vec<(Point, Point)> = from.iter().copied().zip(to.iter().copied()).collect();
        let tried = (0..5).flat_map(|one| (one + 1..5).map(move |other| (one, other)));
        let (missed, best) = tried
            .filter_map(|(one, other)| {
                let found = Self::through(&[pairs[one], pairs[other]])?;
                let mut missed: Vec<f32> = pairs.iter().map(|pair| found.misses(pair)).collect();
                missed.sort_by(f32::total_cmp);
                Some((missed[2], found))
            })
            .min_by(|one, other| one.0.total_cmp(&other.0))?;
        let near = (WIDEST * missed.sqrt()).max(LEAST).powi(2);
        let fitting: Vec<(Point, Point)> = pairs
            .into_iter()
            .filter(|pair| best.misses(pair) <= near)
            .collect();
        Self::through(&fitting)
    }

    fn misses(&self, (from, to): &(Point, Point)) -> f32 {
        let (x, y) = self.of(*from);
        (x - to.0).powi(2) + (y - to.1).powi(2)
    }

    fn through(pairs: &[(Point, Point)]) -> Option<Self> {
        let count = pairs.len() as f32;
        let middle = |of: fn(&(Point, Point)) -> Point| {
            let sum = pairs
                .iter()
                .map(of)
                .fold((0.0, 0.0), |sum, point| (sum.0 + point.0, sum.1 + point.1));
            (sum.0 / count, sum.1 / count)
        };
        let (from, to) = (middle(|pair| pair.0), middle(|pair| pair.1));
        let (mut turn, mut lean, mut size) = (0.0, 0.0, 0.0);
        for (one, other) in pairs {
            let (x, y) = (one.0 - from.0, one.1 - from.1);
            let (right, down) = (other.0 - to.0, other.1 - to.1);
            turn += x * right + y * down;
            lean += x * down - y * right;
            size += x * x + y * y;
        }
        let (turn, lean) = (turn / size, lean / size);
        let found = Self {
            turn,
            lean,
            right: to.0 - turn * from.0 + lean * from.1,
            down: to.1 - lean * from.0 - turn * from.1,
        };
        (turn.is_finite() && turn.hypot(lean) > f32::EPSILON).then_some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::{Placing, Point};

    const FROM: [Point; 5] = [(10., 10.), (50., 12.), (30., 35.), (15., 60.), (48., 61.)];

    fn is_near(one: Point, other: Point) -> bool {
        (one.0 - other.0).hypot(one.1 - other.1) < 0.01
    }

    #[test]
    fn one_wrong_point_does_not_pull_the_rest_away() {
        let mut to = FROM.map(|(x, y)| (200.0 - 2.0 * y, 2.0 * x + 7.0));
        to[2] = (0.0, 0.0);

        let found = Placing::between(&FROM, &to).map(|found| (found, found.back()));

        assert!(found.is_some_and(|(there, back)| {
            [0, 1, 3, 4]
                .into_iter()
                .all(|at| is_near(there.of(FROM[at]), to[at]) && is_near(back.of(to[at]), FROM[at]))
        }));
    }

    #[test]
    fn points_in_one_place_have_no_placing() {
        assert!(Placing::between(&[(3.0, 3.0); 5], &FROM).is_none());
    }
}
