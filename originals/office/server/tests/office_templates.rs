use acloud_office::{Limits, OfficeKind, open};
use app::support::office_new::template_bytes;

#[test]
fn gallery_files_open_for_editing_and_match_their_format() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = std::fs::read_dir(root.join("resources/templates")).expect("catalog");
    let mut count = 0;
    for file in files {
        let path = file.expect("entry").path();
        let id = path.file_stem().and_then(|s| s.to_str()).expect("id");
        let preview = root.join(format!("public/templates/{id}.png"));
        assert!(preview.is_file(), "{id}");
        for kind in [
            OfficeKind::Document,
            OfficeKind::Spreadsheet,
            OfficeKind::Presentation,
        ] {
            let bytes = template_bytes(kind, id);
            if path.extension().is_some_and(|ext| ext == kind.extension()) {
                let bytes = bytes.expect("registered template");
                let opened = open(kind, bytes.to_vec(), &Limits::STANDARD).expect("open template");
                assert!(opened.read_only.is_none(), "{id}: {:?}", opened.read_only);
                count += 1;
            } else {
                assert!(bytes.is_none(), "{id}");
            }
        }
    }
    assert_eq!(count, 48);
    assert!(template_bytes(OfficeKind::Document, "../resume-de").is_none());
}

#[test]
fn presentation_templates_have_five_reusable_layouts() {
    use acloud_office::OfficeModel;
    let kind = OfficeKind::Presentation;
    for name in [
        "pitch",
        "lesson",
        "portfolio",
        "project",
        "training",
        "review",
    ] {
        for locale in ["en", "de"] {
            let bytes = template_bytes(kind, &format!("{name}-{locale}")).expect("deck");
            let opened = open(kind, bytes.to_vec(), &Limits::STANDARD).expect("open");
            let OfficeModel::Presentation(deck) = &opened.model else {
                panic!("deck")
            };
            assert_eq!(deck.layouts.len(), 5);
            assert!(
                deck.layouts
                    .iter()
                    .all(|layout| !layout.placeholders.is_empty())
            );
        }
    }
}
