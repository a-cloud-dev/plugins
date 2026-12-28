use gridcraft_engine::Session;
use gridcraft_engine::core::DateSystem;
use gridcraft_engine::core::date::serial_from_ymd;

const DAY: f64 = 86_400.0;

fn serial([year, month, day, hour, minute, second]: [u32; 6]) -> Option<f64> {
    let whole = serial_from_ymd(DateSystem::D1900, year.into(), month.into(), day.into())?;
    let seconds = (hour * 60 + minute) * 60 + second;
    Some(whole + f64::from(seconds) / DAY)
}

pub fn set(session: &mut Session) {
    if let (Some(now), Ok(document)) = (office_bridge::now(), session.doc_mut()) {
        document.calc.fixed_now = serial(now);
    }
}

#[cfg(test)]
mod tests {
    use super::serial;

    #[test]
    fn a_quarter_of_a_day_is_six_in_the_morning() {
        assert_eq!(serial([2026, 12, 28, 6, 0, 0]), Some(46384.25));
    }
}
