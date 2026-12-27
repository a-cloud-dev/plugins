use super::{Done, NAME, PITCH, Table};
use serde_json::json;

const SEEDS: u64 = 25;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }
}

fn act(table: &mut Table, dice: &mut Dice, who: usize) -> bool {
    let shapes = table.shapes(who).unwrap_or_default();
    let count = u64::try_from(shapes.len().max(1)).unwrap_or(1);
    let mut one = || {
        let at = usize::try_from(dice.roll(count)).unwrap_or(0);
        shapes.get(at).cloned().unwrap_or_default()
    };
    let (shape, other) = (one(), one());
    let number = dice.roll(500);
    let place = number % 6;
    let (id, params) = match dice.roll(26) {
        0 => (
            "slide.new",
            json!({ "at": place, "title": format!("New {number}") }),
        ),
        1 => ("slide.delete", json!({ "index": place })),
        2 => ("slide.move", json!({ "from": place, "to": number % 4 })),
        3 => ("slide.duplicate", json!({ "index": place })),
        4..=6 => ("slide.go", json!({ "index": place })),
        7 => ("edit.undo", json!({})),
        8 => ("edit.redo", json!({})),
        9 => ("arrange.group", json!({ "ids": [shape, other] })),
        10 => ("arrange.ungroup", json!({ "ids": [shape] })),
        11 => ("edit.delete", json!({ "ids": [shape] })),
        12 => ("insert.table", json!({ "rows": 2, "cols": 3 })),
        13 => ("table.insertRowBelow", json!({ "id": shape, "row": 0 })),
        14 => (
            "section.add",
            json!({ "name": format!("Part {number}"), "at": place }),
        ),
        15 => ("arrange.bringToFront", json!({ "ids": [shape] })),
        16 => (
            "shape.move",
            json!({ "ids": [shape], "dx": number, "dy": 3 }),
        ),
        17 => ("format.bold", json!({})),
        18 => ("animation.add", json!({ "ids": [shape], "effect": "fade" })),
        24 => (
            "comment.add",
            json!({ "text": format!("say {number}"), "id": shape }),
        ),
        25 => ("table.deleteColumn", json!({ "id": shape, "col": 0 })),
        19 | 20 => (
            "insert.textBox",
            json!({ "rect": [number, 10, 90, 40], "text": format!("box {number}") }),
        ),
        _ => {
            let start = json!({ "id": shape, "at": [0, 0] });
            if table.people[who].run("text.edit", &start).is_err() {
                return false;
            }
            ("text.insert", json!({ "text": format!("{number} ") }))
        }
    };
    table.people[who].run(id, &params).is_ok()
}

#[test]
fn whatever_three_people_do_at_once_ends_in_one_presentation() -> Done {
    for seed in 1..SEEDS {
        let mut dice = Dice(seed);
        let mut table = Table::with(PITCH, 3)?;
        let mut done = 0;
        for _ in 0..50 {
            let who = usize::try_from(dice.roll(3)).unwrap_or(0);
            done += u32::from(act(&mut table, &mut dice, who));
            if dice.roll(3) == 0 {
                let who = usize::try_from(dice.roll(3)).unwrap_or(0);
                let told = table.tell(who);
                told.map_err(|error| format!("seed {seed}: {error}"))?;
            }
            if dice.roll(9) == 0 {
                let bytes = table.people[who].agreed(NAME, false)?;
                let reader = (who + 1) % 3;
                table.people[reader]
                    .renew(NAME, &bytes, false)
                    .map_err(|error| format!("seed {seed} reads: {error}"))?;
            }
        }
        let agreed = table.agree();
        agreed.map_err(|error| format!("seed {seed}: {error}"))?;
        assert!(done > 25, "only {done} of 50 commands ran");
    }
    Ok(())
}
