use std::ops::RangeInclusive;

use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, NaiveTime, Timelike};

use super::model::{Frequency, NDay, RecurrenceRule, Weekday};
use super::time::parse_local;

const MOST_PERIODS: u32 = 40_000;
const MOST_DATES: usize = 500_000;
const WEEK: i64 = 7;

struct Pattern<'a> {
    rule: &'a RecurrenceRule,
    start: NaiveDateTime,
    first_day: i64,
}

fn number(day: Weekday) -> i64 {
    day as i64
}

fn weekday_of(date: NaiveDate) -> i64 {
    i64::from(date.weekday().num_days_from_monday())
}

fn has(list: Option<&Vec<i32>>, place: i64, length: i64) -> bool {
    list.is_none_or(|list| {
        list.iter()
            .map(|wanted| i64::from(*wanted))
            .any(|wanted| wanted == place || wanted == place - length - 1)
    })
}

fn month_length(date: NaiveDate) -> i64 {
    let first = date.with_day(1).unwrap_or(date);
    (first + Months::new(1) - first).num_days()
}

fn year_length(date: NaiveDate) -> i64 {
    if date.leap_year() { 366 } else { 365 }
}

impl Pattern<'_> {
    fn is_yearly(&self) -> bool {
        self.rule.frequency == Frequency::Yearly
    }

    fn week_start(&self, date: NaiveDate) -> NaiveDate {
        date - Duration::days((weekday_of(date) - self.first_day).rem_euclid(WEEK))
    }

    fn period(&self, step: u32) -> Option<RangeInclusive<NaiveDate>> {
        let first = self.start.date();
        let later = |from: NaiveDate, count: i64| from.checked_add_signed(Duration::days(count));
        let days = |from: NaiveDate, count: i64| Some(from..=later(from, count - 1)?);
        match self.rule.frequency {
            Frequency::Yearly => {
                let year = first.year().checked_add(i32::try_from(step).ok()?)?;
                let year = NaiveDate::from_ymd_opt(year, 1, 1)?;
                days(year, year_length(year))
            }
            Frequency::Monthly => {
                let month = first.with_day(1)?.checked_add_months(Months::new(step))?;
                days(month, month_length(month))
            }
            Frequency::Weekly => days(later(self.week_start(first), WEEK * i64::from(step))?, WEEK),
            _ => days(later(first, step.into())?, 1),
        }
    }

    fn fits_weekday(&self, date: NaiveDate, wanted: &[NDay]) -> bool {
        let is_in_month = self.rule.frequency == Frequency::Monthly || self.rule.by_month.is_some();
        let (place, length) = if is_in_month {
            (i64::from(date.day()), month_length(date))
        } else {
            (i64::from(date.ordinal()), year_length(date))
        };
        wanted
            .iter()
            .filter(|entry| number(entry.day) == weekday_of(date))
            .any(|entry| match entry.nth_of_period.map(i64::from) {
                None | Some(0) => true,
                Some(nth) if nth > 0 => (place - 1) / WEEK + 1 == nth,
                Some(nth) => (length - place) / WEEK + 1 == -nth,
            })
    }

    fn fits_week(&self, date: NaiveDate) -> bool {
        let Some(wanted) = &self.rule.by_week_no else {
            return true;
        };
        let middle = self.week_start(date) + Duration::days(3);
        let end = NaiveDate::from_ymd_opt(middle.year(), 12, 28).unwrap_or(middle);
        let last = self.week_start(end) + Duration::days(3);
        let week = i64::from(middle.ordinal0()) / WEEK + 1;
        has(Some(wanted), week, i64::from(last.ordinal0()) / WEEK + 1)
    }

    fn fits(&self, date: NaiveDate) -> bool {
        let rule = self.rule;
        let first = self.start.date();
        let in_month = |month: &String| month.trim_end_matches('L').parse() == Ok(date.month());
        let is_free = rule.by_day.is_none() && rule.by_month_day.is_none();
        let needs_month = self.is_yearly()
            && is_free
            && rule.by_month.is_none()
            && rule.by_year_day.is_none()
            && rule.by_week_no.is_none();
        let needs_day = is_free
            && rule.by_year_day.is_none()
            && rule.by_week_no.is_none()
            && matches!(rule.frequency, Frequency::Yearly | Frequency::Monthly);
        let needs_weekday = rule.by_day.is_none()
            && (rule.frequency == Frequency::Weekly
                || (rule.by_week_no.is_some() && rule.by_month_day.is_none()));
        rule.by_month
            .as_ref()
            .is_none_or(|list| list.iter().any(in_month))
            && has(
                rule.by_month_day.as_ref(),
                date.day().into(),
                month_length(date),
            )
            && has(
                rule.by_year_day.as_ref(),
                date.ordinal().into(),
                year_length(date),
            )
            && self.fits_week(date)
            && rule
                .by_day
                .as_ref()
                .is_none_or(|wanted| self.fits_weekday(date, wanted))
            && (!needs_month || date.month() == first.month())
            && (!needs_day || date.day() == first.day())
            && (!needs_weekday || weekday_of(date) == weekday_of(first))
    }

    fn times(&self) -> Vec<NaiveTime> {
        let start = self.start.time();
        let sorted = |list: Option<&Vec<u32>>, own: u32| {
            let mut list = list.cloned().unwrap_or_else(|| vec![own]);
            list.sort_unstable();
            list.dedup();
            list
        };
        let minutes = sorted(self.rule.by_minute.as_ref(), start.minute());
        sorted(self.rule.by_hour.as_ref(), start.hour())
            .into_iter()
            .flat_map(|hour| minutes.iter().map(move |minute| (hour, *minute)))
            .filter_map(|(hour, minute)| NaiveTime::from_hms_opt(hour, minute, start.second()))
            .collect()
    }

    fn chosen(&self, all: Vec<NaiveDateTime>) -> Vec<NaiveDateTime> {
        let length = i64::try_from(all.len()).unwrap_or(0);
        if self.rule.by_set_position.is_none() {
            return all;
        }
        let places = 1_i64..;
        places
            .zip(all)
            .filter(|(place, _)| has(self.rule.by_set_position.as_ref(), *place, length))
            .map(|(_, at)| at)
            .collect()
    }

    fn interval(&self) -> u32 {
        self.rule.interval.unwrap_or(1).max(1)
    }

    fn unit(&self) -> Option<i64> {
        match self.rule.frequency {
            Frequency::Hourly => Some(3600),
            Frequency::Minutely => Some(60),
            Frequency::Secondly => Some(1),
            _ => None,
        }
    }

    fn first_step(&self, from: NaiveDateTime) -> u32 {
        let (first, date) = (self.start.date(), from.date());
        let days = (date - first).num_days();
        let years = i64::from(date.year()) - i64::from(first.year());
        let months = years * 12 + i64::from(date.month()) - i64::from(first.month());
        let passed = match (self.unit(), self.rule.frequency) {
            (Some(unit), _) => (from - self.start).num_seconds() / unit,
            (None, Frequency::Yearly) => years,
            (None, Frequency::Monthly) => months,
            (None, Frequency::Weekly) => days / WEEK,
            _ => days,
        };
        let step = passed / i64::from(self.interval()) - 1;
        u32::try_from(step.max(0)).unwrap_or(u32::MAX)
    }

    fn by_day(&self, step: u32, times: &[NaiveTime]) -> Option<Vec<NaiveDateTime>> {
        let period = self.period(step.checked_mul(self.interval())?)?;
        let days = period
            .start()
            .iter_days()
            .take_while(|day| day <= period.end());
        let all = days
            .filter(|day| self.fits(*day))
            .flat_map(|day| times.iter().map(move |time| day.and_time(*time)))
            .collect();
        Some(self.chosen(all))
    }

    fn by_clock(&self, step: u32, unit: i64) -> Option<Vec<NaiveDateTime>> {
        let seconds = unit * i64::from(self.interval());
        let passed = seconds.checked_mul(step.into())?;
        let at = self
            .start
            .checked_add_signed(Duration::try_seconds(passed)?)?;
        let is_in = |list: Option<&Vec<u32>>, value: u32| list.is_none_or(|l| l.contains(&value));
        let is_wanted = self.fits(at.date())
            && is_in(self.rule.by_hour.as_ref(), at.hour())
            && is_in(self.rule.by_minute.as_ref(), at.minute());
        Some(if is_wanted { vec![at] } else { Vec::new() })
    }

    fn walk(&self, from: Option<NaiveDateTime>, visit: &mut dyn FnMut(NaiveDateTime) -> bool) {
        let first = from.map_or(0, |from| self.first_step(from));
        let times = self.times();
        let mut seen = 0;
        for step in (0..MOST_PERIODS).map_while(|index| first.checked_add(index)) {
            let found = match self.unit() {
                Some(unit) => self.by_clock(step, unit),
                None => self.by_day(step, &times),
            };
            let Some(found) = found else {
                return;
            };
            seen += found.len();
            let mut later = found.into_iter().filter(|at| *at >= self.start);
            if seen > MOST_DATES || !later.all(&mut *visit) {
                return;
            }
        }
    }
}

pub(super) fn visit(
    rule: &RecurrenceRule,
    start: NaiveDateTime,
    from: Option<NaiveDateTime>,
    visit: &mut dyn FnMut(NaiveDateTime) -> bool,
) {
    let pattern = Pattern {
        rule,
        start,
        first_day: number(rule.first_day_of_week.unwrap_or(Weekday::Mo)),
    };
    let until = rule
        .until
        .as_deref()
        .and_then(|until| parse_local(until).ok());
    let mut left = rule.count.unwrap_or(u32::MAX);
    pattern.walk(from.filter(|_| rule.count.is_none()), &mut |at| {
        if left == 0 || until.is_some_and(|until| at > until) {
            return false;
        }
        left -= 1;
        visit(at)
    });
}

pub(super) fn count_before(
    rule: &RecurrenceRule,
    start: NaiveDateTime,
    end: NaiveDateTime,
) -> usize {
    let mut count = 0;
    let endless = RecurrenceRule {
        until: None,
        ..rule.clone()
    };
    visit(&endless, start, None, &mut |at| {
        let is_before = at < end;
        count += usize::from(is_before);
        is_before
    });
    count
}
