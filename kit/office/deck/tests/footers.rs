use office_deck::Editor;
use serde_json::{Value, json};

type Done = Result<(), String>;

macro_rules! template {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!("../../../../plugins/office/templates/", $name)),
        )
    };
}

const TEMPLATES: [(&str, &[u8]); 13] = [
    template!("blank-de.pptx"),
    template!("lesson-de.pptx"),
    template!("lesson-en.pptx"),
    template!("pitch-de.pptx"),
    template!("pitch-en.pptx"),
    template!("portfolio-de.pptx"),
    template!("portfolio-en.pptx"),
    template!("project-de.pptx"),
    template!("project-en.pptx"),
    template!("review-de.pptx"),
    template!("review-en.pptx"),
    template!("training-de.pptx"),
    template!("training-en.pptx"),
];

#[test]
fn every_template_shows_the_footer_and_the_date_on_its_slides() -> Done {
    let asked = json!({ "footer": true, "footerText": "Vertraulich", "date": true, "dateText": "1. Mai", "slideNumber": true });
    for (name, bytes) in TEMPLATES {
        let mut editor = Editor::open(name, bytes, None)?;
        editor.run("design.headerFooter", &asked)?;
        let mut editor = Editor::open(name, &editor.save(name)?, None)?;
        let slides = editor.view()["slides"].as_array().map_or(0, Vec::len);
        assert!(slides > 0, "{name}");
        for index in 0..slides {
            let slide = editor.run("slide.inspect", &json!({ "index": index }))?;
            let shapes: Value = slide["value"]["shapes"].clone();
            let shown = shapes.to_string();
            assert!(shown.contains("Vertraulich"), "{name} {index}: footer");
            assert!(shown.contains("1. Mai"), "{name} {index}: date");
        }
    }
    Ok(())
}
