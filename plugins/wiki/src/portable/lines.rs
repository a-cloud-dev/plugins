const NEXT_LINE: f64 = 0.5;
const NEXT_WORD: f64 = 0.18;
const WIDEST_LETTERS: f64 = 0.8;
const LEAST_LETTERS: usize = 2;

#[derive(Clone, Copy)]
pub struct Matrix(pub [f64; 6]);

impl Matrix {
    pub const SAME: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub const fn moved(x: f64, y: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    pub fn then(self, next: Self) -> Self {
        let ([a, b, c, d, e, f], [g, h, i, j, k, l]) = (self.0, next.0);
        Self([
            a.mul_add(g, b * i),
            a.mul_add(h, b * j),
            c.mul_add(g, d * i),
            c.mul_add(h, d * j),
            e.mul_add(g, f * i) + k,
            e.mul_add(h, f * j) + l,
        ])
    }

    const fn origin(self) -> (f64, f64) {
        (self.0[4], self.0[5])
    }
}

enum Step {
    Same,
    Gap(f64),
    Line,
}

#[derive(Default)]
pub struct Lines {
    pub text: String,
    end: Option<(f64, f64)>,
    stands_alone: bool,
    letters: Vec<(usize, f64)>,
}

fn step(from: Matrix, end: (f64, f64)) -> Step {
    let [along_x, along_y, up_x, up_y, x, y] = from.0;
    let size = up_x.hypot(up_y).max(f64::MIN_POSITIVE);
    let length = along_x.hypot(along_y).max(f64::MIN_POSITIVE);
    let (over, up) = (x - end.0, y - end.1);
    let along = over.mul_add(along_x, up * along_y) / length / size;
    let beside = over.mul_add(along_y, -(up * along_x)) / length / size;
    if beside.abs() > NEXT_LINE {
        Step::Line
    } else if along > NEXT_WORD || along < -1.0 {
        Step::Gap(along)
    } else {
        Step::Same
    }
}

impl Lines {
    fn part(&mut self, sign: char) {
        if !self.text.is_empty() && !self.text.ends_with(char::is_whitespace) {
            self.text.push(sign);
        }
    }

    fn join_letters(&mut self) {
        let letters = std::mem::take(&mut self.letters);
        if letters.len() < LEAST_LETTERS {
            return;
        }
        let least = letters.iter().map(|(_, gap)| *gap).fold(1.0, f64::min);
        for (place, gap) in letters.into_iter().rev() {
            if gap < least * 1.5 {
                self.text.remove(place);
            }
        }
    }

    pub fn end_line(&mut self) {
        self.end = None;
        self.join_letters();
        self.stands_alone = true;
        self.part('\n');
    }

    fn stand_apart(&mut self, gap: f64, is_letter: bool) {
        let place = self.text.len();
        self.part(' ');
        let is_apart = self.text.len() > place;
        if is_apart && is_letter && self.stands_alone && (0.0..WIDEST_LETTERS).contains(&gap) {
            self.letters.push((place, gap));
        } else {
            self.join_letters();
        }
        self.stands_alone = is_letter;
    }

    pub fn put(&mut self, text: &str, from: Matrix, to: Matrix) {
        let is_letter = text.chars().all(char::is_alphabetic);
        match self.end.map(|end| step(from, end)) {
            Some(Step::Gap(gap)) => self.stand_apart(gap, is_letter),
            Some(Step::Same) if !self.text.ends_with(char::is_whitespace) => {
                self.join_letters();
                self.stands_alone = false;
            }
            Some(Step::Same) => self.stands_alone = is_letter,
            Some(Step::Line) | None => {
                self.end_line();
                self.stands_alone = is_letter;
            }
        }
        if text.trim().is_empty() {
            self.join_letters();
            self.part(' ');
        } else {
            self.text.push_str(text);
        }
        self.end = Some(to.origin());
    }
}
