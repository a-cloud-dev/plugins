use mail_parser::DateTime;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const LENGTHS: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

fn day_part(text: &str) -> Option<DateTime> {
    let mut parts = text.trim().splitn(3, '-');
    let day: u8 = parts.next()?.trim().parse().ok()?;
    let name = parts.next()?;
    let month = MONTHS
        .iter()
        .position(|one| one.eq_ignore_ascii_case(name))?;
    let year: u16 = parts.next()?.parse().ok()?;
    let is_real = (1000..=9999).contains(&year) && day > 0 && day <= LENGTHS[month];
    is_real.then(|| DateTime {
        year,
        month: u8::try_from(month + 1).unwrap_or(1),
        day,
        hour: 0,
        minute: 0,
        second: 0,
        tz_before_gmt: false,
        tz_hour: 0,
        tz_minute: 0,
    })
}

pub fn parse_date(text: &str) -> Option<i64> {
    day_part(text).map(|day| day.to_timestamp())
}

fn number(text: &str, most: u8) -> Option<u8> {
    let is_two = text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit());
    let value = text.parse().ok().filter(|value| is_two && *value <= most)?;
    Some(value)
}

pub fn parse_date_time(text: &str) -> Option<i64> {
    let (clock, zone) = text.trim().rsplit_once(' ')?;
    let (date, time) = clock.trim().split_once(' ')?;
    let mut parts = time.trim().split(':');
    let mut next = |most| parts.next().and_then(|part| number(part, most));
    let (hour, minute, second) = (next(23)?, next(59)?, next(60)?);
    let is_before = match zone.as_bytes().first()? {
        b'+' => false,
        b'-' => true,
        _ => return None,
    };
    let moment = DateTime {
        hour,
        minute,
        second,
        tz_before_gmt: is_before,
        tz_hour: number(zone.get(1..3)?, 23)?,
        tz_minute: number(zone.get(3..)?, 59)?,
        ..day_part(date)?
    };
    parts.next().is_none().then(|| moment.to_timestamp())
}

pub fn format_internal(timestamp: i64) -> String {
    let at = DateTime::from_timestamp(timestamp);
    let month = MONTHS[usize::from(at.month.clamp(1, 12)) - 1];
    format!(
        "{:02}-{month}-{:04} {:02}:{:02}:{:02} +0000",
        at.day, at.year, at.hour, at.minute, at.second
    )
}
