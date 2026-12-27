use std::io::Read;

use super::Speller;

pub type Tried = Result<(), Box<dyn std::error::Error>>;

const LIST: &[u8] = include_bytes!("../../../../../plugins/office/surface/assets/words/german.dat");

fn speller() -> Result<Speller, Box<dyn std::error::Error>> {
    let mut list = Vec::new();
    flate2::read::GzDecoder::new(LIST).read_to_end(&mut list)?;
    let mut speller = Speller::default();
    speller.teach("german", &list)?;
    Ok(speller)
}

pub fn wrong<'a>(speller: &Speller, text: &'a str, lang: &str) -> Vec<&'a str> {
    let runs = [(0..text.len(), Some(lang.to_owned()))];
    let places = speller.slips(text, &runs).into_iter();
    places.filter_map(|(place, _)| text.get(place)).collect()
}

#[test]
fn everyday_text_is_right() -> Tried {
    let speller = speller()?;
    let text = "Sehr geehrte Damen und Herren, vielen Dank für Ihre Anfrage vom 14. März. \
        Anbei erhalten Sie das überarbeitete Angebot; die Lieferzeit beträgt voraussichtlich drei Wochen. \
        Bitte prüfen Sie die Umsatzentwicklung, den Quartalsbericht und die Mitarbeiterzufriedenheit. \
        Wir müssten außerdem die Zuständigkeiten klären, damit's keine Missverständnisse gibt. \
        Größere Änderungen besprächen wir gern telefonisch. Mit freundlichen Grüßen";
    assert_eq!(wrong(&speller, text, "de-DE"), Vec::<&str>::new());
    Ok(())
}

#[test]
fn joined_words_and_numbers_are_right() -> Tried {
    let speller = speller()?;
    let text = "Donaudampfschifffahrtsgesellschaft Lieferantenbewertung umweltfreundlich \
        Büro-Adresse abzuschicken zweihundertdreißig dreiunddreißigste E-Mail-Verteiler \
        Ein- und Ausgang Arbeitszeiterfassungssystem ausgeklappt";
    assert_eq!(wrong(&speller, text, "de-DE"), Vec::<&str>::new());
    Ok(())
}

#[test]
fn what_can_be_done_with_a_thing_is_right() -> Tried {
    let speller = speller()?;
    let text = "Alles ist auffindbar, auswählbar und unverschiebbar. Die wiederauffindbaren \
        Notizen, ein anpassbares Raster. Auffindbarkeit";
    assert_eq!(wrong(&speller, text, "de-DE"), Vec::<&str>::new());
    assert_eq!(
        wrong(&speller, "auffintbar erkembar", "de-DE"),
        ["auffintbar", "erkembar"]
    );
    Ok(())
}

#[test]
fn slips_are_found_and_the_right_word_comes_first() -> Tried {
    let speller = speller()?;
    let pairs = [
        ("Rechtschriebung", "Rechtschreibung"),
        ("Addresse", "Adresse"),
        ("vieleicht", "vielleicht"),
        ("nähmlich", "nämlich"),
        ("warscheinlich", "wahrscheinlich"),
        ("daß", "dass"),
        ("Fluß", "Fluss"),
        ("gross", "groß"),
        ("projekt", "Projekt"),
        ("Rückrat", "Rückgrat"),
        ("Packet", "Paket"),
        ("Strasse", "Straße"),
        ("Hauptstrasse", "Hauptstraße"),
        ("Rythmus", "Rhythmus"),
        ("entfehlen", "empfehlen"),
        ("sehrgut", "sehr gut"),
        ("Umsatzentwiklung", "Umsatzentwicklung"),
        ("Büro-Addresse", "Büro-Adresse"),
    ];
    for (slip, meant) in pairs {
        assert!(!speller.right(slip, "de-DE"), "{slip}");
        let guesses = speller.guesses(slip, "de-DE");
        assert_eq!(guesses.first().map(String::as_str), Some(meant), "{slip}");
    }
    Ok(())
}

#[test]
fn addresses_numbers_and_capitals_are_left_alone() -> Tried {
    let speller = speller()?;
    let text =
        "mara@beispiel.example https://beispiel.example/pfaad www.beispiel.example B2B XYZQ ab1c";
    assert_eq!(wrong(&speller, text, "de-DE"), Vec::<&str>::new());
    Ok(())
}

#[test]
fn switzerland_writes_without_the_sharp_s() -> Tried {
    let speller = speller()?;
    assert!(speller.right("Strasse", "de-CH") && speller.right("grösser", "de-CH"));
    assert!(!speller.right("Straße", "de-CH"));
    assert_eq!(
        speller
            .guesses("Strassse", "de-CH")
            .first()
            .map(String::as_str),
        Some("Strasse")
    );
    Ok(())
}

#[test]
fn a_word_once_kept_stays_right() -> Tried {
    let mut speller = speller()?;
    assert!(!speller.right("Quarkus", "de-DE"));
    speller.learn(["Quarkus".to_owned()]);
    speller.ignore("Blorix".to_owned());
    assert!(speller.right("Quarkus", "de-DE") && speller.right("Blorix", "de-DE"));
    speller.learn([]);
    assert!(!speller.right("Quarkus", "de-DE") && speller.right("Blorix", "de-DE"));
    Ok(())
}

#[test]
fn words_between_two_languages_are_left_alone() -> Tried {
    let speller = speller()?;
    let runs = [(0..5, Some("de-DE".to_owned())), (5..20, None)];
    assert_eq!(speller.slips("Fehlre Fehlre", &runs), []);
    let runs = [
        (0..3, Some("de-DE".to_owned())),
        (3..6, Some("de-AT".to_owned())),
    ];
    assert_eq!(speller.slips("Fehlre", &runs), [(0..6, "de-DE".to_owned())]);
    Ok(())
}

#[test]
fn english_is_checked_where_it_is_asked_for() -> Tried {
    let speller = Speller::with_english();
    let text = "Our well-known colour doesn't fade; the reciept arrived tommorow in Blorix.";
    assert_eq!(
        wrong(&speller, text, "en-GB"),
        ["reciept", "tommorow", "Blorix"]
    );
    assert_eq!(
        speller
            .guesses("reciept", "en-US")
            .first()
            .map(String::as_str),
        Some("receipt")
    );
    assert_eq!(
        wrong(&Speller::default(), text, "en-GB"),
        Vec::<&str>::new()
    );
    assert_eq!(
        wrong(&speller, "Rien ne va plus", "fr-FR"),
        Vec::<&str>::new()
    );
    Ok(())
}

#[test]
fn a_damaged_list_is_refused() {
    let mut speller = Speller::default();
    assert!(speller.teach("german", &[9, 0, 0, 0, 1]).is_err());
    assert!(speller.teach("german", &[3, 0, 0, 0, 0, 9, 0]).is_err());
    assert!(!speller.knows("de-DE") && speller.right("Fehlre", "de-DE"));
}

#[test]
fn only_lists_that_are_missing_are_wanted() -> Tried {
    let mut speller = speller()?;
    let langs = ["de-CH", "fr-FR", "en-US", "it-IT", "fr-BE", "pt-PT"];
    assert_eq!(speller.wanted(langs), ["french", "portuguese"]);
    assert!(speller.teach("french", b"no list").is_err());
    assert_eq!(speller.wanted(["fr"]), ["french"]);
    assert!(speller.right("maisson", "fr"));
    Ok(())
}
