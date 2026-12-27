#[acloud::data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Skipped {
    pub broken: usize,
    pub nameless: usize,
    pub large: usize,
    pub full: usize,
    pub hidden: usize,
}

impl Skipped {
    pub const fn total(&self) -> usize {
        self.broken + self.nameless + self.large + self.full + self.hidden
    }

    pub const fn plus(&self, other: &Self) -> Self {
        Self {
            broken: self.broken + other.broken,
            nameless: self.nameless + other.nameless,
            large: self.large + other.large,
            full: self.full + other.full,
            hidden: self.hidden + other.hidden,
        }
    }
}
