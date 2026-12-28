use office_bridge::Lock;
use office_word::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, String>;

const FILE: &[u8] = include_bytes!("../../../../plugins/office/templates/report-en.docx");
const NAME: &str = "a.docx";
const WORD: &str = "Größe 7";
const LOCKED: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0];

fn locked() -> Outcome<Vec<u8>> {
    craft_offcrypto::encrypt(FILE, WORD).map_err(|error| error.to_string())
}

fn text(editor: &mut Editor) -> Outcome<String> {
    let value = editor.run("document.text", &json!({}))?;
    Ok(value["value"].to_string())
}

fn write(editor: &mut Editor, text: &str) -> Outcome {
    let params = json!({ "text": text });
    editor.run("text.insert", &params).map(drop)
}

#[test]
fn a_saved_file_keeps_its_password() -> Outcome {
    let mut editor = Editor::open(NAME, &locked()?, Some(WORD))?;
    write(&mut editor, "geheim")?;
    let [saved, again] = [editor.save(NAME)?, editor.save(NAME)?];
    assert!(saved.starts_with(LOCKED) && saved != again);
    let once = craft_offcrypto::decrypt(&saved, Some(WORD)).map_err(|error| error.to_string())?;
    assert!(once.starts_with(b"PK"), "{:?}", once.first_chunk::<4>());
    assert!(text(&mut Editor::open(NAME, &saved, Some(WORD))?)?.contains("geheim"));
    for wrong in [None, Some(""), Some("größe 7")] {
        let told = Editor::open(NAME, &saved, wrong).err();
        assert!(told.is_some_and(|told| told.contains("password")));
    }
    assert_eq!(editor.losses(NAME, &locked()?)?, json!([]));
    Ok(())
}

#[test]
fn a_kind_without_encryption_says_that_the_password_is_gone() -> Outcome {
    let editor = Editor::open(NAME, &locked()?, Some(WORD))?;
    for name in ["a.txt", "a.rtf", "a.html"] {
        assert!(!editor.save(name)?.starts_with(LOCKED));
        let told = editor.losses(name, &locked()?)?.to_string();
        assert!(told.contains("password"), "{name}");
    }
    Ok(())
}

#[test]
fn the_other_kinds_with_encryption_keep_the_password_too() -> Outcome {
    let editor = Editor::open(NAME, &locked()?, Some(WORD))?;
    let open_text = editor.save("a.odt")?;
    let told = Editor::open("a.odt", &open_text, None).err();
    assert!(told.is_some_and(|told| told.contains("password")));
    let mut editor = Editor::open("a.odt", &open_text, Some(WORD))?;
    write(&mut editor, "geheim")?;
    let back = editor.save(NAME)?;
    assert!(back.starts_with(LOCKED));
    assert!(text(&mut Editor::open(NAME, &back, Some(WORD))?)?.contains("geheim"));
    Ok(())
}

#[test]
fn a_second_person_works_on_after_a_save() -> Outcome {
    let before = locked()?;
    let mut people = [
        Editor::open(NAME, &before, Some(WORD))?,
        Editor::open(NAME, &before, Some(WORD))?,
    ];
    for person in &mut people {
        person.run("room.start", &json!({}))?;
    }
    let [first, second] = &mut people;
    write(first, "eins")?;
    let mut change: Value = first.run("room.mine", &json!({}))?["value"].take();
    change["own"] = json!(true);
    first.run("room.take", &change)?;
    change["own"] = json!(false);
    second.run("room.take", &change)?;
    let saved = first.agreed(NAME, false)?;
    assert!(saved.starts_with(LOCKED));
    second.renew(NAME, &saved, false)?;
    write(second, "zwei")?;
    let saved = second.save(NAME)?;
    let (plain, lock) = Lock::of(&saved, Some(WORD))?;
    assert!(lock.is_some());
    let both = text(&mut Editor::open(NAME, &plain, None)?)?;
    assert!(both.contains("eins") && both.contains("zwei"), "{both}");
    Ok(())
}

#[test]
fn a_password_is_set_changed_and_taken_away() -> Outcome {
    let mut editor = Editor::open(NAME, FILE, None)?;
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
    let mut editor = Editor::open(NAME, FILE, None)?;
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
