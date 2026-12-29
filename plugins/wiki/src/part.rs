use acloud::prelude::*;

const LAST: i64 = 10_000;

#[derive(Clone, Copy)]
pub struct Turn {
    page: i64,
    pub size: i64,
}

#[data]
pub struct Part {
    pub page: i64,
    pub from: i64,
    pub to: i64,
    pub total: i64,
}

impl Turn {
    pub fn to(page: &str, size: i64) -> Self {
        let page = page.parse().unwrap_or(0).clamp(0, LAST);
        Self { page, size }
    }

    pub const fn first(size: i64) -> Self {
        Self { page: 0, size }
    }

    pub const fn skip(self) -> i64 {
        self.page * self.size
    }

    pub fn read<R>(self, read: impl Fn(Self) -> Result<Vec<R>>) -> Result<(Vec<R>, Self)> {
        let rows = read(self)?;
        if rows.is_empty() && self.page > 0 {
            let first = Self::first(self.size);
            return Ok((read(first)?, first));
        }
        Ok((rows, self))
    }

    pub fn part(self, shown: usize, total: i64) -> Option<Part> {
        (total > self.size).then(|| Part {
            page: self.page,
            from: self.skip() + 1,
            to: self.skip() + shown as i64,
            total,
        })
    }
}
