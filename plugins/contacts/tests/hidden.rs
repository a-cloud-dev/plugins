use crate::kit::Kit;
use acloud::collections::Role;
use acloud::serde_json::json;

#[test]
fn a_hidden_contact_leaves_the_list_of_one_person_only() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    kit.post("/many", json!({"text": "Tom Berg"}));
    kit.put("/labels/apply", json!({"ids": [id], "add": ["Choir"]}));
    let book = kit.book();
    kit.share(&book, "2", Role::View);
    kit.put("/hidden", json!({"ids": [id], "on": true}));
    assert_eq!(kit.names("/"), ["Tom Berg"]);
    assert_eq!(kit.props("/")["found"]["total"], 1);
    assert!(kit.names("/?label=Choir").is_empty());
    assert_eq!(kit.names("/?view=hidden"), ["Ida Lund"]);
    assert_eq!(kit.names("/?q=ida"), ["Ida Lund"]);
    assert_eq!(kit.data("/ids").as_array().map(Vec::len), Some(1));
    assert_eq!(kit.person(id)["hidden"], true);
    assert_eq!(kit.ben().names("/"), ["Ida Lund", "Tom Berg"]);
    kit.ada().put("/hidden", json!({"ids": [id], "on": false}));
    assert_eq!(kit.names("/"), ["Ida Lund", "Tom Berg"]);
}

#[test]
fn a_hidden_contact_keeps_its_place_in_labels_and_strangers_hide_nothing() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    kit.put("/labels/apply", json!({"ids": [id], "add": ["Choir"]}));
    kit.put("/hidden", json!({"ids": [id], "on": true}));
    kit.put("/labels", json!({"from": "Choir", "name": "Singers"}));
    assert_eq!(kit.person(id)["fields"]["labels"], json!(["Singers"]));
    kit.ben().put("/hidden", json!({"ids": [id], "on": false}));
    assert!(kit.ada().names("/").is_empty());
}

#[test]
fn letters_lead_to_the_right_page_without_the_hidden_ones() {
    let mut kit = Kit::start();
    let lines = |letter: char| {
        let all: Vec<String> = (0..75).map(|n| format!("{letter}{n:02} Test")).collect();
        all.join("\n")
    };
    kit.post("/many", json!({"text": lines('A')}));
    kit.post("/many", json!({"text": lines('B')}));
    kit.post("/many", json!({"text": lines('C')}));
    let page = |kit: &mut Kit| kit.props("/")["found"]["letters"][2]["page"].clone();
    assert_eq!(page(&mut kit), 1);
    let ids = kit.data("/ids");
    let some: Vec<_> = ids.as_array().into_iter().flatten().take(60).collect();
    kit.put("/hidden", json!({"ids": some, "on": true}));
    assert_eq!(kit.props("/")["found"]["total"], 165);
    assert_eq!(page(&mut kit), 0);
}
