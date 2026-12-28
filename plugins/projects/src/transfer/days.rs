use super::sheet::Sheet;
use crate::dates;

const NOON: i64 = 43_200;
const MONTHS: [&[&str]; 12] = [
    &["jan"],
    &["feb"],
    &["mar", "mär", "mrz"],
    &["apr"],
    &["may", "mai"],
    &["jun"],
    &["jul"],
    &["aug"],
    &["sep"],
    &["oct", "okt"],
    &["nov"],
    &["dec", "dez"],
];
const MOMENTS: [&str; 6] = [
    "created",
    "updated",
    "resolved",
    "completed",
    "due",
    "start",
];

#[acloud::data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Order {
    Day,
    Month,
}

#[derive(Default)]
pub struct Days {
    order: Option<Order>,
    pub now: i64,
    pub open: Option<String>,
}

fn day_of(text: &str) -> &str {
    text.split([' ', 'T']).next().unwrap_or_default()
}

fn is_dated(cell: &str) -> bool {
    let start = cell.as_bytes();
    let is_slash = |at: usize| start.get(at) == Some(&b'/');
    (is_slash(1) || is_slash(2)) && start[0].is_ascii_digit()
}

fn numbers(text: &str) -> Option<(u32, u32)> {
    if !is_dated(text) {
        return None;
    }
    let mut parts = day_of(text.trim()).split('/');
    let (one, other, year) = (parts.next()?, parts.next()?, parts.next()?);
    let is_year = [2, 4].contains(&year.len()) && year.bytes().all(|b| b.is_ascii_digit());
    let is_whole = is_year && parts.next().is_none() && one.len() <= 2 && other.len() <= 2;
    let read = (one.parse().ok()?, other.parse().ok()?);
    is_whole.then_some(read)
}

fn proven(text: &str) -> Option<Order> {
    match numbers(text)? {
        (13..=31, 1..=12) => Some(Order::Day),
        (1..=12, 13..=31) => Some(Order::Month),
        _ => None,
    }
}

fn is_open(text: &str) -> bool {
    let fits = |number: u32| (1..=12).contains(&number);
    numbers(text).is_some_and(|(one, other)| fits(one) && fits(other) && one != other)
}

fn plain(text: &str) -> bool {
    let time = text.split_once(' ').map(|(_, time)| time.trim());
    time.is_none_or(|time| clock(time).is_some())
}

fn within(cell: &str) -> &str {
    cell.split(';').next().unwrap_or_default().trim()
}

fn logged(cell: &str) -> &str {
    cell.rsplit(';').nth(2).unwrap_or_default().trim()
}

fn used(sheet: &Sheet) -> impl Iterator<Item = &str> {
    let rows = 0..sheet.rows.len();
    rows.flat_map(move |row| {
        let moments = MOMENTS.iter().flat_map(move |name| sheet.all(row, name));
        let own = sheet.all(row, "own").filter(|cell| plain(cell));
        let said = sheet.all(row, "comment").map(within);
        moments.chain(own).chain(said).chain(works(sheet, row))
    })
}

fn works(sheet: &Sheet, row: usize) -> impl Iterator<Item = &str> {
    sheet.all(row, "work").map(logged)
}

impl Days {
    pub fn of(sheet: &Sheet, chosen: Option<Order>) -> Self {
        let cells = sheet.rows.iter().flat_map(csv::StringRecord::iter);
        let dated = cells.filter(|cell| is_dated(cell)).map(within);
        let logged = (0..sheet.rows.len()).flat_map(|row| works(sheet, row));
        let (mut day, mut month, mut has_open) = (false, false, false);
        for cell in dated.chain(logged) {
            match proven(cell) {
                Some(Order::Day) => day = day || plain(cell),
                Some(Order::Month) => month = month || plain(cell),
                None => has_open = has_open || is_open(cell),
            }
        }
        let order = match (day, month) {
            (true, false) => Some(Order::Day),
            (false, true) => Some(Order::Month),
            _ => chosen,
        };
        let is_asked = has_open && order.is_none();
        let open = is_asked.then(|| used(sheet).find(|cell| is_open(cell)));
        Self {
            order,
            now: dates::now(),
            open: open.flatten().map(str::to_owned),
        }
    }

    pub fn is_open(&self, text: &str) -> bool {
        self.order.is_none() && is_open(text)
    }

    fn day(&self, text: &str) -> Option<i64> {
        let day = day_of(text.trim());
        let mut parts = day.split(['/', '.']);
        let (one, Some(other), Some(year), None) =
            (parts.next()?, parts.next(), parts.next(), parts.next())
        else {
            return dates::parse_date(day);
        };
        if self.is_open(day) {
            return None;
        }
        let number = |part: &str| part.parse::<i64>().ok().filter(|_| part.len() <= 4);
        if one.len() == 4 {
            return dates::of_parts(number(one)?, number(other)?, number(year)?);
        }
        let is_swapped = match proven(day) {
            Some(order) => order == Order::Month,
            None => self.order == Some(Order::Month) && numbers(day).is_some(),
        };
        let (date, month) = if is_swapped {
            (other, one)
        } else {
            (one, other)
        };
        let is_named = |names: &&[&str]| names.iter().any(|name| name.eq_ignore_ascii_case(month));
        let month = match MONTHS.iter().position(is_named) {
            Some(at) => at as i64 + 1,
            None => number(month)?,
        };
        let century = if year.len() == 2 { 2000 } else { 0 };
        dates::of_parts(century + number(year)?, month, number(date)?)
    }

    pub fn is_ahead(&self, text: &str) -> bool {
        self.day(text)
            .is_some_and(|day| day > self.now + dates::DAY)
    }

    fn usual(&self, text: &str) -> Option<i64> {
        self.day(text).filter(|seconds| dates::is_usual(*seconds))
    }

    pub fn is_read(&self, text: &str) -> bool {
        self.usual(text).is_some()
    }

    pub fn date(&self, text: &str) -> Option<String> {
        self.usual(text).map(dates::date_text)
    }

    pub fn told(&self, text: &str) -> Option<i64> {
        let text = text.trim();
        let time = text.split_once([' ', 'T']);
        let time = time.and_then(|(_, time)| clock(time));
        Some(self.usual(text)? + time.unwrap_or(NOON))
    }

    pub fn moment(&self, text: &str) -> Option<i64> {
        self.told(text).map(|at| at.min(self.now))
    }
}

fn clock(text: &str) -> Option<i64> {
    let mut words = text.split_whitespace();
    let time = words.next()?;
    let half = words.next().unwrap_or_default().to_lowercase();
    let mut parts = time.split(':');
    let hour: i64 = parts.next()?.parse().ok()?;
    let minute: i64 = parts.next()?.get(..2)?.parse().ok()?;
    let hour = match half.as_str() {
        "pm" => hour % 12 + 12,
        "am" => hour % 12,
        _ => hour,
    };
    let fits = (0..24).contains(&hour) && (0..60).contains(&minute);
    fits.then_some(hour * 3600 + minute * 60)
}

#[cfg(test)]
mod tests {
    use super::{Days, Order};

    fn days(order: Option<Order>) -> Days {
        Days {
            order,
            now: crate::dates::DAY * 30_000,
            open: None,
        }
    }

    #[test]
    fn a_moment_is_read_with_its_time_and_never_lies_ahead() {
        let moment = |text: &str| days(None).moment(text);
        assert_eq!(moment("02/Jan/1970 1:30 PM"), Some(86_400 + 48_600));
        assert_eq!(moment("1970-01-02T00:05:00.000Z"), Some(86_400 + 300));
        assert_eq!(moment("02/Jan/1970 12:05 AM"), Some(86_400 + 300));
        assert_eq!(moment("1970-01-02"), Some(86_400 + 43_200));
        assert_eq!(moment("yesterday"), None);
    }

    #[test]
    fn days_and_months_as_numbers_are_never_guessed() {
        let read = |order, text: &str| days(order).date(text);
        let june = Some("2025-06-05".to_owned());
        assert_eq!(read(Some(Order::Month), "6/5/2025 10:30"), june);
        assert_eq!(read(Some(Order::Day), "5/6/25"), june);
        assert_eq!(read(None, "6/5/2025 10:30"), None);
        assert_eq!(read(None, "6/21/2025"), Some("2025-06-21".to_owned()));
        assert_eq!(read(Some(Order::Month), "05.06.2025 10:30"), june);
        assert_eq!(read(None, "2025/06/05"), june);
        assert_eq!(read(None, "31/31/2025"), None);
    }
}
