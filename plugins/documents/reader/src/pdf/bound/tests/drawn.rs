use super::super::losses;
use super::{holds, leaves, made, opened};

fn drawn(parts: &[&str]) -> Vec<u8> {
    let mut file = String::from("%PDF-1.7\n");
    let mut starts = String::new();
    for (at, part) in parts.iter().enumerate() {
        starts.push_str(&format!("{:010} 00000 n \n", file.len()));
        file.push_str(&format!("{} 0 obj{part}endobj\n", at + 1));
    }
    let (end, size) = (file.len(), parts.len() + 1);
    file.push_str(&format!(
        "xref\n0 {size}\n0000000000 65535 f \n{starts}trailer<</Size {size}/Root 1 0 R>>\nstartxref\n{end}\n%%EOF"
    ));
    file.into_bytes()
}

const PICTURE: &str =
    "/Type/XObject/Subtype/Image/Width 1/Height 1/BitsPerComponent 8/ColorSpace/DeviceRGB/Length 3";
const WHITE: &str = "/WhitePoint[0.95 1 1.09]";

#[test]
fn the_colours_a_file_sets_for_everything_stay_without_being_named() {
    let coloured = drawn(&[
        "<</Type/Catalog/Pages 2 0 R>>",
        "<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2/MediaBox[0 0 200 200]/Resources 5 0 R>>",
        "<</Type/Page/Parent 2 0 R/Contents 8 0 R>>",
        "<</Type/Page/Parent 2 0 R/Contents 9 0 R>>",
        &format!(
            "<</XObject<</Im0 6 0 R/Im1 7 0 R>>/ColorSpace<</DefaultRGB[/CalRGB<<{WHITE}>>]/DefaultGray[/CalGray<<{WHITE}>>]/DefaultCMYK 10 0 R/Spare[/CalRGB<<{WHITE}>>]>>>>"
        ),
        &format!("<<{PICTURE}>>stream\none\nendstream"),
        &format!("<<{PICTURE}>>stream\ntwo\nendstream"),
        "<</Length 23>>stream\n1 0 0 rg /Im0 Do 0 0 m \nendstream",
        "<</Length 23>>stream\n1 0 0 rg /Im1 Do 0 0 m \nendstream",
        "[/DeviceN[/Cyan/Magenta/Yellow/Black]/DeviceCMYK 11 0 R]",
        "<</FunctionType 4/Domain[0 1 0 1 0 1 0 1]/Range[0 1 0 1 0 1 0 1]/Length 2>>stream\n{}\nendstream",
    ]);
    let part = made(&[&coloured], &[(0, 0, 0)]);

    assert!(holds(&part, "one") && !holds(&part, "two"));
    assert!(!holds(&part, "Spare"));
    let kept = ["DefaultRGB", "DefaultGray", "DefaultCMYK"].map(|name| holds(&part, name));
    assert_eq!(kept, [true; 3]);
}

#[test]
fn an_enclosed_file_without_a_name_is_asked_about_too() {
    let enclosing = drawn(&[
        "<</Type/Catalog/Pages 2 0 R/AF[5 0 R 6 0 R]/Names<</EmbeddedFiles<</Names[(plan) 5 0 R]>>>>>>",
        "<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2/MediaBox[0 0 200 200]>>",
        "<</Type/Page/Parent 2 0 R>>",
        "<</Type/Page/Parent 2 0 R/Annots[<</Subtype/FileAttachment/Rect[0 0 9 9]/FS 7 0 R>>]>>",
        "<</Type/Filespec/EF<</F 8 0 R>>>>",
        "<</Type/Filespec/Desc(Lageplan)/EF<</F 8 0 R>>>>",
        "<</Type/Filespec/EF<</F 8 0 R>>>>",
        "<</Type/EmbeddedFile/Length 3>>stream\none\nendstream",
    ]);
    let lost = |page| losses(&[opened(&enclosing)], &[leaves(&[(0, page, 0)])]).files;

    assert_eq!(lost(0), [""]);
    assert_eq!(lost(1), ["plan", "Lageplan"]);
}
