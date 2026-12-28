use gridcraft_xlsx::testing::encrypt_workbook;
use office_bridge::Lock;
use office_grid::Editor;
use serde_json::json;

type Outcome<T = ()> = Result<T, String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "a.xlsx";
const WORD: &str = "Größe 7";
const LOCKED: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0];

fn opened() -> Outcome<Editor> {
    let mut editor = Editor::open(NAME, &encrypt_workbook(BLANK, WORD), Some(WORD))?;
    editor.run("cell.set", &json!({ "cell": "A1", "input": "geheim" }))?;
    Ok(editor)
}

fn text(editor: &mut Editor) -> String {
    editor.view()["cell"]["text"].to_string()
}

#[test]
fn a_saved_workbook_keeps_its_password() -> Outcome {
    let editor = opened()?;
    let [saved, again] = [editor.save(NAME)?, editor.save(NAME)?];
    assert!(saved.starts_with(LOCKED) && saved != again);
    assert!(text(&mut Editor::open(NAME, &saved, Some(WORD))?).contains("geheim"));
    for wrong in [None, Some(""), Some("größe 7")] {
        let told = Editor::open(NAME, &saved, wrong).err();
        assert!(told.is_some_and(|told| told.contains("password")));
    }
    assert!(editor.save("a.xlsm")?.starts_with(LOCKED));
    Ok(())
}

#[test]
fn a_kind_without_encryption_says_that_the_password_is_gone() -> Outcome {
    let editor = opened()?;
    let before = encrypt_workbook(BLANK, WORD);
    let kinds = |name: &str| Ok::<_, String>(editor.losses(name, &before)?.to_string());
    assert_eq!(kinds(NAME)?, "[]");
    for name in ["a.csv", "a.tsv", "a.pdf"] {
        assert!(!editor.save(name)?.starts_with(LOCKED));
        assert!(kinds(name)?.contains("password"), "{name}");
    }
    Ok(())
}

#[test]
fn a_second_person_works_on_after_a_save() -> Outcome {
    let before = encrypt_workbook(BLANK, WORD);
    let mut people = [
        Editor::open(NAME, &before, Some(WORD))?,
        Editor::open(NAME, &before, Some(WORD))?,
    ];
    for person in &mut people {
        person.run("room.start", &json!({}))?;
    }
    let [first, second] = &mut people;
    first.run("cell.set", &json!({ "cell": "A1", "input": "eins" }))?;
    let mut change = first.run("room.mine", &json!({}))?["value"].take();
    change["own"] = json!(true);
    first.run("room.take", &change)?;
    change["own"] = json!(false);
    second.run("room.take", &change)?;
    let saved = first.agreed(NAME, false)?;
    assert!(saved.starts_with(LOCKED));
    second.renew(NAME, &saved, false)?;
    second.run("cell.set", &json!({ "cell": "A2", "input": "zwei" }))?;
    let (plain, _) = Lock::of(&second.save(NAME)?, Some(WORD))
        .map(|(plain, lock)| (plain.into_owned(), lock.is_some()))?;
    let mut both = Editor::open(NAME, &plain, None)?;
    for (cell, input) in [("A1", "eins"), ("A2", "zwei")] {
        both.run("edit.goTo", &json!({ "reference": cell }))?;
        assert!(text(&mut both).contains(input), "{cell}");
    }
    Ok(())
}

#[test]
fn a_password_is_set_changed_and_taken_away() -> Outcome {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    for word in ["eins", WORD] {
        editor.lock(Some(word))?;
        let saved = editor.save(NAME)?;
        assert!(saved.starts_with(LOCKED));
        assert!(Editor::open(NAME, &saved, Some("anders")).is_err());
        Editor::open(NAME, &saved, Some(word))?;
    }
    assert!(editor.lock(Some(&"x".repeat(256))).is_err());
    assert!(editor.save(NAME)?.starts_with(LOCKED));
    editor.lock(None)?;
    assert!(editor.save(NAME)?.starts_with(b"PK"));
    Ok(())
}

#[test]
fn a_file_that_lost_its_password_is_not_locked_again() -> Outcome {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    let bare = editor.save(NAME)?;
    editor.lock(Some(WORD))?;
    let locked = editor.save(NAME)?;
    let mut other = Editor::open(NAME, &locked, Some(WORD))?;
    other.run("room.start", &json!({}))?;
    other.renew(NAME, &bare, false)?;
    assert!(other.save(NAME)?.starts_with(b"PK"));
    let told = other.renew(NAME, &locked, false).err();
    assert!(told.is_some_and(|told| told.contains("password")));
    Ok(())
}
