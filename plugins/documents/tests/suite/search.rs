use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::order::{bill, confirm, learnt, post, row, three};
use super::own::{field, fill, tag};
use super::world::{all_done, give, names, props, shelf, started};

pub fn found(app: &mut TestApp, words: &str) -> Vec<String> {
    let words = words
        .replace('%', "%25")
        .replace('&', "%26")
        .replace('+', "%2B");
    names(&shelf(app, &format!("?order=name&words={words}")))
}

pub fn offered(app: &mut TestApp, words: &str, language: &str) -> Vec<String> {
    let path = format!("/suggested?language={language}&words={words}");
    let list = props(app.visit(Method::Get, &path, &json!({})));
    let list = list.as_array().cloned().unwrap_or_default();
    let words = |one: Value| one["words"].as_str().unwrap_or_default().to_owned();
    list.into_iter().map(words).collect()
}

fn alike(app: &mut TestApp, name: &str) -> Vec<String> {
    let path = format!("/documents/{}/alike", row(app, name)["id"]);
    let list = props(app.visit(Method::Get, &path, &json!({})));
    let list = list.as_array().cloned().unwrap_or_default();
    let name = |one: Value| one["name"].as_str().unwrap_or_default().to_owned();
    list.into_iter().map(name).collect()
}

#[test]
fn words_are_joined_by_or_not_and_brackets() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    for (words, wanted) in [
        ("winterreifen oder eiche", vec!["b.pdf", "c.pdf"]),
        ("winterreifen or eiche", vec!["b.pdf", "c.pdf"]),
        ("hafenwerk (bremsen oder eiche)", vec!["a.pdf"]),
        ("-(bremsen oder eiche)", vec!["b.pdf"]),
        ("NICHT hafenwerk", vec!["c.pdf"]),
        (
            "\"neue winterreifen\" oder \"eiche schrank\"",
            vec!["b.pdf"],
        ),
        ("text:eiche", vec!["c.pdf"]),
        ("text:c.pdf", vec![]),
        ("datei:c.pdf", vec!["c.pdf"]),
        ("oder", vec!["a.pdf", "b.pdf", "c.pdf"]),
        ("((\"", vec!["a.pdf", "b.pdf", "c.pdf"]),
        ("eiche:x", vec![]),
        ("a b c d e f g h i j k l m n o p", vec![]),
    ] {
        assert_eq!(found(&mut app, words), wanted, "{words}");
    }
    let many = shelf(&mut app, "?words=a b c d e f g h i j k l m n");
    assert_eq!(many["cut"], json!(true));
    assert_eq!(shelf(&mut app, "?words=eiche")["cut"], json!(false));
    Ok(())
}

#[test]
fn a_word_is_looked_for_in_one_field() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    tag(&mut app, "b.pdf", "Auto");
    let named = json!({ "ids": [row(&mut app, "c.pdf")["id"]], "fields": { "sender": "Öhlmann", "number": "", "amount": "" } });
    post(&mut app, "/fields", &named);
    let all = ["a.pdf", "b.pdf", "c.pdf"];
    for (words, wanted) in [
        ("absender:hafen", vec!["a.pdf", "b.pdf"]),
        ("sender:ohlmann", vec!["c.pdf"]),
        ("-absender:hafen", vec!["c.pdf"]),
        ("art:rechnung", all.to_vec()),
        ("kind:invoice", all.to_vec()),
        ("art:vertrag", vec![]),
        ("schlagwort:auto", vec!["b.pdf"]),
        ("tag:empty", vec!["a.pdf", "c.pdf"]),
        ("-schlagwort:leer", vec!["b.pdf"]),
        ("datum:2025", vec!["a.pdf", "b.pdf"]),
        ("datum:08.2025", vec!["a.pdf"]),
        ("datum:<2025 oder datum:19.9.2025", vec!["b.pdf", "c.pdf"]),
        ("datum:2024..2025-08", vec!["a.pdf", "c.pdf"]),
        ("datum:leer", vec![]),
        ("betrag:1309", vec!["a.pdf", "b.pdf"]),
        ("betrag:>1.309,00", vec![]),
        ("betrag:1000..2000", vec!["a.pdf", "b.pdf"]),
        ("betrag:leer", vec!["c.pdf"]),
        ("nummer:hw-20", vec!["a.pdf", "b.pdf"]),
        ("nummer:leer", vec!["c.pdf"]),
        ("ordner:letters", all.to_vec()),
        ("hinzugefügt:>2020", all.to_vec()),
        ("datum:gestern", vec![]),
        ("absender:leer", vec![]),
    ] {
        assert_eq!(found(&mut app, words), wanted, "{words}");
    }
    Ok(())
}

#[test]
fn fields_of_ones_own_are_asked_together_and_for_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let meter = field(&mut app, "Zähler Nr", "number");
    let paid = field(&mut app, "Bezahlt", "truth");
    let place = field(&mut app, "Ort", "choice");
    let link = field(&mut app, "Gehört zu", "link");
    fill(&mut app, "a.pdf", &meter, "12.5");
    fill(&mut app, "b.pdf", &meter, "20");
    fill(&mut app, "b.pdf", &paid, "yes");
    fill(&mut app, "c.pdf", &place, "2");
    let [one, other] = ["a.pdf", "c.pdf"].map(|name| row(&mut app, name)["id"].clone());
    let linked = json!({ "id": one, "field": link, "other": other, "on": true });
    post(&mut app, "/links", &linked);
    for (words, wanted) in [
        ("\"Zähler Nr\":12,5", vec!["a.pdf"]),
        ("\"zahler nr\":>12", vec!["a.pdf", "b.pdf"]),
        ("bezahlt:ja", vec!["b.pdf"]),
        ("bezahlt:leer", vec!["a.pdf", "c.pdf"]),
        ("ort:garten oder bezahlt:ja", vec!["b.pdf", "c.pdf"]),
        ("ort:keller", vec![]),
        ("\"gehört zu\":leer", vec!["b.pdf"]),
    ] {
        assert_eq!(found(&mut app, words), wanted, "{words}");
    }
    for (own, wanted) in [
        (format!("{meter},,10,;{paid},yes,,"), vec!["b.pdf"]),
        (format!("{meter},,10,;{paid},,,,empty"), vec!["a.pdf"]),
        (format!("{place},,,,empty"), vec!["a.pdf", "b.pdf"]),
        ("999,,,,empty;x".to_owned(), vec!["a.pdf", "b.pdf", "c.pdf"]),
    ] {
        let list = shelf(&mut app, &format!("?order=name&own={own}"));
        assert_eq!(names(&list), wanted, "{own}");
    }
    let without = names(&shelf(&mut app, "?order=name&tag=0"));
    assert_eq!(without, ["a.pdf", "b.pdf", "c.pdf"]);
    assert!(names(&shelf(&mut app, "?kind=0")).is_empty());
    assert!(names(&shelf(&mut app, "?sender=0")).is_empty());
    Ok(())
}

#[test]
fn a_rule_understands_the_same_words() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let rule = json!({ "words": "(bremsen oder eiche) -absender:hafen", "tag": "Holz" });
    post(&mut app, "/rules", &rule);
    learnt(&mut app)?;
    assert_eq!(found(&mut app, "tag:holz"), ["c.pdf"]);
    Ok(())
}

#[test]
fn what_is_typed_is_completed() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    confirm(&mut app, "a.pdf");
    tag(&mut app, "a.pdf", "Hafen und Boot");
    field(&mut app, "Ort am Meer", "choice");
    let mut offers = |words: &str| offered(&mut app, words, "de");

    let harbour = offers("eiche haf");
    assert_eq!(harbour[0], "eiche absender:\"Hafenwerk GmbH\" ");
    assert_eq!(harbour[1], "eiche schlagwort:\"Hafen und Boot\" ");
    assert_eq!(offers("winterr"), ["Winterreifen "]);
    assert_eq!(offers("süß"), ["Süßmilch "]);
    assert_eq!(offers("abs"), ["absender:"]);
    assert_eq!(
        offers("-absender:"),
        ["-absender:\"Hafenwerk GmbH\" ", "-absender:leer "]
    );
    assert_eq!(offers("schlagwort:boo"), ["schlagwort:\"Hafen und Boot\" "]);
    assert_eq!(offers("ort"), ["\"Ort am Meer\":"]);
    assert_eq!(
        offers("\"Ort am Meer\":gar"),
        ["\"Ort am Meer\":\"Garten\" "]
    );
    assert_eq!(offers("art:rechn"), ["art:\"Rechnung\" "]);
    for nothing in ["", "w", "eiche ", "http://x", "qqq", "%2525"] {
        assert!(offers(nothing).is_empty(), "{nothing}");
    }
    assert_eq!(offered(&mut app, "kind:inv", "en"), ["kind:\"Invoice\" "]);
    Ok(())
}

#[test]
fn documents_that_look_the_same_are_shown_beside_one() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let near = alike(&mut app, "a.pdf");
    assert_eq!(near[0], "b.pdf");
    let nobody = props(app.visit(Method::Get, "/documents/999/alike", &json!({})));
    assert!(nobody.as_array().is_none(), "{nobody}");
    Ok(())
}

fn share(app: &mut TestApp) -> acloud::Result<()> {
    let folder = app.stand_ins().add_folder(None, "Team");
    let common = bill("Hafenwerk GmbH", "20.10.2025", "HW-3000", "ein Ruderboot");
    app.stand_ins()
        .add_file(Some(&folder), "common.pdf", &common);
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    give(app, "1", &folder);
    app.sign_in("2", "Ada");
    give(app, "2", &folder);
    app.run_workers()?;
    all_done(app)
}

#[test]
fn nobody_learns_of_the_documents_of_another() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    confirm(&mut app, "a.pdf");
    field(&mut app, "Zählerstand", "number");
    let one = row(&mut app, "a.pdf")["id"].clone();
    share(&mut app)?;

    for words in ["winterr", "hafenw", "zähler", "absender:"] {
        let offers = offered(&mut app, words, "de").join("\n");
        let is_learnt =
            offers.contains("Winter") || offers.contains(":\"H") || offers.contains("Zä");
        assert!(!is_learnt, "{words}: {offers}");
    }
    assert_eq!(names(&shelf(&mut app, "")), ["common.pdf"]);
    assert_eq!(offered(&mut app, "ruder", "de"), ["Ruderboot "]);
    assert!(alike(&mut app, "common.pdf").is_empty());
    let path = format!("/documents/{one}/alike");
    assert!(
        props(app.visit(Method::Get, &path, &json!({})))
            .as_array()
            .is_none()
    );

    let id = row(&mut app, "common.pdf")["id"].clone();
    app.stand_ins().add_group("7", "Team", &[]);
    assert!(offered(&mut app, "ruder", "de").is_empty());
    let path = format!("/documents/{id}/alike");
    assert!(
        props(app.visit(Method::Get, &path, &json!({})))
            .as_array()
            .is_none()
    );
    app.sign_in("1", "Bea");
    assert!(alike(&mut app, "a.pdf").contains(&"common.pdf".to_owned()));
    Ok(())
}
