use super::{Done, PITCH, Table};
use serde_json::{Value, json};

struct Room {
    table: Table,
    id: Value,
}

impl Room {
    fn new(kind: &str) -> Result<Self, String> {
        let mut table = Table::with(PITCH, 2)?;
        let items = json!(["Eins", "Zwei", "Drei"]);
        let params = json!({ "kind": kind, "items": items });
        let id = table.run(0, "insert.smartArt", params)?["id"].take();
        table.agree()?;
        Ok(Self { table, id })
    }

    fn enter(&mut self, who: usize, words: &str) -> Done {
        let found = self.table.run(who, "text.find", json!({ "text": words }))?;
        let shape = json!({ "id": found[0]["shape"], "end": true });
        self.table.run(who, "text.edit", shape).map(|_| ())
    }

    fn write(&mut self, who: usize, words: &str) -> Done {
        let words = json!({ "text": words });
        self.table.run(who, "text.insert", words).map(|_| ())
    }

    fn add(&mut self, who: usize, index: usize, words: &str) -> Done {
        let point = json!({ "id": self.id, "index": index, "text": words });
        self.table.run(who, "smartArt.addNode", point).map(|_| ())
    }

    fn agreed(&mut self) -> Result<Vec<String>, String> {
        self.table.agree()?;
        let mut told = [0, 1].map(|who| {
            let nodes = self
                .table
                .run(who, "smartArt.nodes", json!({ "id": self.id }));
            let nodes = nodes.map(|mut told| told["nodes"].take());
            let nodes = nodes.unwrap_or_default().as_array().cloned();
            let texts = nodes.into_iter().flatten();
            texts
                .map(|node| node["text"].as_str().unwrap_or_default().to_owned())
                .collect::<Vec<_>>()
        });
        assert_eq!(told[0], told[1]);
        Ok(std::mem::take(&mut told[0]))
    }

    fn boxes(&mut self) -> Result<Vec<String>, String> {
        let slide = self.table.run(0, "slide.inspect", json!({}))?;
        let shapes = slide["shapes"].as_array().into_iter().flatten();
        let group = shapes.into_iter().find(|one| one["id"] == self.id);
        let children = group.and_then(|group| group["children"].as_array());
        let children = children.ok_or("no diagram")?;
        Ok(children.iter().map(|one| one["box"].to_string()).collect())
    }
}

#[test]
fn words_of_two_in_one_diagram_both_stay() -> Done {
    for kind in ["process", "orgChart", "matrix", "hBulletList"] {
        let mut room = Room::new(kind)?;
        room.enter(0, "Eins")?;
        room.write(0, " von Ada")?;
        room.enter(1, "Drei")?;
        room.write(1, " von Ben")?;
        assert_eq!(
            room.agreed()?,
            ["Eins von Ada", "Zwei", "Drei von Ben"],
            "{kind}"
        );
        room.enter(1, "Eins")?;
        room.write(0, "!")?;
        room.write(1, " und Ben")?;
        let told = room.agreed()?;
        for words in ["Eins von Ada", "!", " und Ben"] {
            assert!(told[0].contains(words), "{kind} {told:?}");
        }
    }
    Ok(())
}

#[test]
fn who_writes_in_a_shape_goes_on_while_the_other_adds_points() -> Done {
    for kind in ["process", "cycle", "matrix"] {
        let mut room = Room::new(kind)?;
        room.enter(0, "Zwei")?;
        room.write(0, " a")?;
        room.add(1, 0, "Neu")?;
        room.table.agree()?;
        room.write(0, "b")?;
        room.add(1, 0, "Noch")?;
        room.write(0, "c")?;
        assert_eq!(
            room.agreed()?,
            ["Eins", "Noch", "Neu", "Zwei abc", "Drei"],
            "{kind}"
        );
        room.write(0, "d")?;
        room.add(0, 4, "Letzter")?;
        let told = room.agreed()?;
        assert_eq!(told[3..], ["Zwei abcd", "Drei", "Letzter"], "{kind}");
    }
    Ok(())
}

#[test]
fn points_added_by_both_at_once_stand_beside_each_other() -> Done {
    for kind in ["process", "cycle", "matrix", "pyramid"] {
        let mut room = Room::new(kind)?;
        room.add(0, 0, "Von Ada")?;
        room.add(1, 2, "Von Ben")?;
        let all = ["Eins", "Von Ada", "Zwei", "Drei", "Von Ben"];
        assert_eq!(room.agreed()?, all, "{kind}");
        let mut boxes = room.boxes()?;
        let count = boxes.len();
        boxes.sort();
        boxes.dedup();
        assert_eq!(boxes.len(), count, "{kind}");
        room.add(0, 1, "Danach")?;
        assert_eq!(room.agreed()?[2], "Danach", "{kind}");
    }
    Ok(())
}
