const COLUMNS: &str = include_str!("../files/jira-cloud-columns.txt");
const FILES: &str = "https://harbour.example/rest/api/3/attachment/content/";

pub type Row = Vec<(&'static str, String)>;

pub fn row(key: i64, kind: &str, summary: &str) -> Row {
    vec![
        ("Summary", summary.to_owned()),
        ("Issue key", format!("PIER-{key}")),
        ("Issue id", (10_400 + key).to_string()),
        ("Issue Type", kind.to_owned()),
        ("Status", "To Do".to_owned()),
        ("Project key", "PIER".to_owned()),
        ("Project name", "Pier".to_owned()),
        ("Project type", "software".to_owned()),
        ("Priority", "Medium".to_owned()),
        ("Reporter", "Ben".to_owned()),
        ("Reporter Id", "712020:ben-account".to_owned()),
        ("Creator", "Ben".to_owned()),
        ("Creator Id", "712020:ben-account".to_owned()),
        ("Created", format!("{key:02}/Mar/25 1:15 PM")),
        ("Updated", "20/Mar/25 9:05 AM".to_owned()),
        ("Last Viewed", "21/Mar/25 8:00 AM".to_owned()),
        ("Votes", "0".to_owned()),
        ("Work Ratio", "-1".to_owned()),
        ("Custom field (Rank)", format!("0|i000{key:02}:")),
        ("Status Category", "To Do".to_owned()),
    ]
}

pub fn with(mut row: Row, more: &[(&'static str, &str)]) -> Row {
    let titles: Vec<&str> = more.iter().map(|(title, _)| *title).collect();
    row.retain(|(title, _)| !titles.contains(title));
    row.extend(
        more.iter()
            .map(|(title, cell)| (*title, (*cell).to_owned())),
    );
    row
}

pub fn file(day: &str, name: &str, number: u32) -> String {
    format!("{day};712020:ben-account;{name};{FILES}{number}")
}

pub fn written(rows: &[Row]) -> String {
    let columns: Vec<&str> = COLUMNS.lines().collect();
    let mut out = csv::Writer::from_writer(Vec::new());
    out.write_record(&columns).unwrap();
    for row in rows {
        let mut left = row.clone();
        let cells: Vec<String> = columns
            .iter()
            .map(|column| {
                let at = left.iter().position(|(title, _)| title == column);
                at.map(|at| left.remove(at).1).unwrap_or_default()
            })
            .collect();
        assert!(left.is_empty(), "no column for {left:?}");
        out.write_record(cells).unwrap();
    }
    String::from_utf8(out.into_inner().unwrap()).unwrap()
}

pub fn export() -> String {
    let photo = file("04/Mar/25 2:00 PM", "crack; north side.jpg", 20_001);
    written(&[
        row(1, "Epic", "Open the pier in May"),
        with(
            row(2, "Task", "Paint the railing"),
            &[
                ("Parent", "10401"),
                ("Parent summary", "Open the pier in May"),
                ("Labels", "paint"),
                ("Labels", "north"),
                ("Original estimate", "4620"),
                ("Remaining Estimate", "3600"),
                ("Due date", "02/May/25 12:00 AM"),
                ("Inward issue link (Blocks)", "PIER-3"),
                ("Attachment", &photo),
                (
                    "Comment",
                    "05/Mar/25 1:15 PM;712020:ben-account;Two coats; the second on Friday",
                ),
                ("Comment", "06/Mar/25 7:40 AM;712020:ben-account;Dry"),
            ],
        ),
        with(
            row(3, "Bug", "The lamp at the end is dark"),
            &[
                ("Parent", "10401"),
                ("Status", "Done"),
                ("Resolved", "12/Mar/25 4:30 PM"),
                ("Outward issue link (Blocks)", "PIER-2"),
                ("Custom field (Epic Name)", ""),
            ],
        ),
    ])
}
