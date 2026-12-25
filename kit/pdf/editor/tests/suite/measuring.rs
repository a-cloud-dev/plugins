use crate::made::{act, again, ask, desk, pages, stream, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

const MM: f64 = 72.0 / 25.4;

fn measure(desk: &mut Desk, extent: &str, points: Value, gauge: Value) -> Value {
    let order = json!({ "on": "comment", "do": "measure", "page": 0, "extent": extent, "points": points, "gauge": gauge, "look": { "color": "#d92d20" } });
    let answer = act(desk, order);
    answer["view"]["comments"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone()
}

fn plan(real: f64, unit: &str, comma: bool) -> Value {
    json!({ "paper": 1.0, "real": real, "unit": unit, "places": 2, "comma": comma })
}

#[test]
fn a_line_on_a_plan_says_how_long_the_wall_is() {
    let mut desk = desk(pages(&["plan"]));
    let line = json!([[100, 200], [100.0 + 50.0 * MM, 200]]);

    let made = measure(&mut desk, "distance", line.clone(), plan(0.05, "m", true));
    assert_eq!(made["text"], "2,50 m");
    assert_eq!(made["intent"], "LineDimension");

    let long = measure(&mut desk, "distance", line, plan(100.0, "ft", false));
    assert_eq!(long["text"], "5,000.00 ft");
    let kept = again(&desk).view().unwrap();
    assert_eq!(kept["comments"][0]["text"], "2,50 m");
}

#[test]
fn a_room_has_an_outline_and_an_area() {
    let mut desk = desk(pages(&["plan"]));
    let (a, b) = (100.0, 100.0 + 40.0 * MM);
    let room = json!([[a, a], [b, a], [b, b], [a, b]]);

    let area = measure(&mut desk, "area", room.clone(), plan(0.1, "m", true));
    assert_eq!(area["text"], "16,00 m²");
    let path = measure(&mut desk, "perimeter", room, plan(0.1, "m", true));
    assert_eq!(path["text"], "12,00 m");
}

#[test]
fn a_turned_page_measures_the_same() {
    let mut desk = desk(pages(&["plan"]));
    act(
        &mut desk,
        json!({ "on": "sheet", "do": "turn", "pages": [0], "by": 90 }),
    );
    let line = json!([[100, 200], [100, 200.0 + 30.0 * MM]]);
    let made = measure(&mut desk, "distance", line, plan(1.0, "cm", true));
    assert_eq!(made["text"], "30,00 cm");
}

#[test]
fn a_crossed_area_is_refused() {
    let mut desk = desk(pages(&["plan"]));
    let bow = json!([[100, 100], [200, 200], [200, 100], [100, 200]]);
    let order = json!({ "on": "comment", "do": "measure", "page": 0, "extent": "area", "points": bow, "gauge": plan(1.0, "m", true) });
    assert!(desk.act(&order.to_string(), None).is_err());
}

#[test]
fn points_jump_to_the_drawn_lines() {
    let file = written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Invented plan) >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 400] /Contents 5 0 R >>".into(),
        stream("100 100 m 300 100 l S"),
    ]);
    let mut desk = desk(file);
    let mut near = |x: f64, y: f64| {
        ask(
            &mut desk,
            json!({ "ask": "snap", "page": 0, "at": [x, y], "reach": 6 }),
        )
    };

    assert_eq!(
        near(97.0, 303.0),
        json!({ "at": [100.0, 300.0], "kind": "end" })
    );
    assert_eq!(near(201.0, 298.0)["kind"], "middle");
    assert_eq!(near(150.0, 303.0)["at"], json!([150.0, 300.0]));
    assert_eq!(near(150.0, 340.0), Value::Null);
}
