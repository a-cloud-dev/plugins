use super::*;

const NOW: i64 = 1_803_978_000;

fn wish(at: &str, rule: &str) -> Wish {
    let rules = acloud::serde_json::from_str(&format!("[{rule}]"));
    Wish {
        title: Some("Water the plants".to_owned()),
        due: Some(Some(Due {
            at: at.to_owned(),
            time_zone: Some("Europe/Berlin".to_owned()),
        })),
        rules: rules.ok(),
        ..Wish::default()
    }
}

fn done() -> Wish {
    Wish {
        is_done: Some(true),
        ..Wish::default()
    }
}

fn due(data: &str) -> Option<String> {
    task(data)?.due.map(|due| due.at)
}

#[test]
fn a_task_is_written_read_closed_and_opened_again() {
    let data = new_task("t", &wish("2027-03-02T09:00:00", ""), NOW).unwrap();
    assert!(data.contains("TRIGGER:PT0S"));
    assert!(data.find("BEGIN:VTIMEZONE") < data.find("BEGIN:VTODO"));
    assert_eq!(due(&data).as_deref(), Some("2027-03-02T09:00:00"));
    let closed = changed_task(&data, &done(), NOW).unwrap();
    assert_eq!(task(&closed).unwrap().done_at, Some(NOW));
    let again = Wish {
        is_done: Some(false),
        ..Wish::default()
    };
    let opened = changed_task(&closed, &again, NOW).unwrap();
    assert_eq!(task(&opened), task(&data));
}

#[test]
fn a_repeating_task_goes_on_to_its_next_date_until_none_is_left() {
    let rule = r#"{"frequency": "weekly", "count": 2}"#;
    let data = new_task("t", &wish("2027-03-02", rule), NOW).unwrap();
    let next = changed_task(&data, &done(), NOW).unwrap();
    assert_eq!(due(&next).as_deref(), Some("2027-03-09"));
    assert_eq!(task(&next).unwrap().done_at, None);
    let last = changed_task(&next, &done(), NOW).unwrap();
    assert!(task(&last).unwrap().done_at.is_some());
}

#[test]
fn a_daily_task_left_for_weeks_goes_on_from_today() {
    let rule = r#"{"frequency": "daily"}"#;
    let data = new_task("t", &wish("2027-01-02T09:00:00", rule), NOW).unwrap();
    let next = changed_task(&data, &done(), NOW).unwrap();
    assert_eq!(due(&next).as_deref(), Some("2027-03-02T09:00:00"));
}

#[test]
fn the_days_between_start_and_due_stay() {
    let data = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:x\r\nDTSTART;VALUE=DATE:20270301\r\nDUE;VALUE=DATE:20270303\r\nRRULE:FREQ=WEEKLY\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let next = changed_task(data, &done(), NOW).unwrap();
    assert!(next.contains("DTSTART;VALUE=DATE:20270308"));
    assert_eq!(due(&next).as_deref(), Some("2027-03-10"));
}

#[test]
fn a_task_of_a_phone_with_only_a_due_date_is_read() {
    let data = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:x\r\nSUMMARY:Bread\r\nDUE;VALUE=DATE:20270302\r\nRRULE:FREQ=DAILY\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let found = task(data).unwrap();
    assert_eq!(found.due.unwrap().at, "2027-03-02");
    assert!(found.rules.is_empty());
    let gone = Wish {
        due: Some(None),
        ..Wish::default()
    };
    let free = changed_task(data, &gone, NOW).unwrap();
    assert_eq!(task(&free).unwrap().due, None);
}

#[test]
fn a_star_keeps_the_priority_a_phone_gave_and_hands_it_back() {
    let data = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:x\r\nSUMMARY:Bread\r\nPRIORITY:7\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let starred = |is_starred| Wish {
        is_starred: Some(is_starred),
        ..Wish::default()
    };
    let with = changed_task(data, &starred(true), NOW).unwrap();
    assert!(task(&with).unwrap().is_starred);
    let twice = changed_task(&with, &starred(true), NOW).unwrap();
    let without = changed_task(&twice, &starred(false), NOW).unwrap();
    assert!(without.contains("PRIORITY:7"), "{without}");
    assert!(!without.contains("X-ACLOUD-PRIORITY"), "{without}");
}
