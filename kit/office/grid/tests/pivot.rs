use office_grid::Editor;
use serde_json::json;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

fn summed(
    speech: &str,
    rows: &[(&str, &str)],
    then: &[(&str, &str)],
) -> Result<Vec<String>, String> {
    let mut editor = Editor::open("blank.xlsx", BLANK, None)?;
    editor.speak(speech);
    let list = [("Monat", "Umsatz")];
    for (at, (first, second)) in list.iter().chain(rows).enumerate() {
        for (column, text) in [("A", first), ("B", second)] {
            let cell = format!("{column}{}", at + 1);
            editor.run("edit.goTo", &json!({ "reference": cell }))?;
            editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
        }
    }
    let source = format!("A1:B{}", rows.len() + 1);
    let mut made = json!({ "source": source, "destination": "D1", "rows": ["Monat"] });
    made["values"] = json!([{ "field": "Umsatz", "func": "sum" }]);
    editor.run("insert.pivotTable", &made)?;
    editor.run("edit.goTo", &json!({ "reference": "D2" }))?;
    for (id, value) in then {
        editor.run(
            id,
            &serde_json::from_str(value).map_err(|error| error.to_string())?,
        )?;
    }
    (2..=rows.len() + 1)
        .map(|row| {
            editor.run("edit.goTo", &json!({ "reference": format!("D{row}") }))?;
            let view = editor.view();
            Ok(view["cell"]["shown"]
                .as_str()
                .unwrap_or_default()
                .to_string())
        })
        .collect()
}

#[test]
fn months_stand_in_the_order_of_the_year() -> Result<(), String> {
    let german = [
        ("März", "3"),
        ("Januar", "1"),
        ("April", "4"),
        ("Februar", "2"),
    ];
    assert_eq!(
        summed("de", &german, &[])?,
        ["Januar", "Februar", "März", "April"]
    );
    let english = [("March", "3"), ("January", "1"), ("April", "4")];
    assert_eq!(summed("en", &english, &[])?, ["January", "March", "April"]);
    let days = [("So", "3"), ("Mi", "1"), ("Mo", "4")];
    assert_eq!(summed("de", &days, &[])?, ["Mo", "Mi", "So"]);
    Ok(())
}

#[test]
fn descending_months_run_backwards_and_other_words_by_letters() -> Result<(), String> {
    let rows = [("Januar", "1"), ("April", "4"), ("Februar", "2")];
    let down = [("pivot.sort", r#"{"field":"Monat","order":"desc"}"#)];
    assert_eq!(summed("de", &rows, &down)?, ["April", "Februar", "Januar"]);
    let words = [("Mai", "1"), ("April", "4"), ("Hafen", "2")];
    assert_eq!(summed("de", &words, &[])?, ["April", "Hafen", "Mai"]);
    Ok(())
}

#[test]
fn the_order_of_the_data_comes_back_when_it_is_asked_for() -> Result<(), String> {
    let rows = [("März", "1"), ("April", "4"), ("Januar", "2")];
    let none = ("pivot.sort", r#"{"field":"Monat","order":"none"}"#);
    let up = ("pivot.sort", r#"{"field":"Monat","order":"asc"}"#);
    assert_eq!(summed("de", &rows, &[none])?, ["März", "April", "Januar"]);
    assert_eq!(
        summed("de", &rows, &[none, up])?,
        ["Januar", "März", "April"]
    );
    Ok(())
}

#[test]
fn the_field_list_calls_the_order_of_the_year_ascending() -> Result<(), String> {
    let mut editor = Editor::open("blank.xlsx", BLANK, None)?;
    editor.speak("de");
    for (cell, text) in [("A1", "Monat"), ("B1", "Zahl"), ("A2", "Mai"), ("B2", "1")] {
        editor.run("edit.goTo", &json!({ "reference": cell }))?;
        editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
    }
    let made = json!({ "source": "A1:B2", "destination": "D1", "rows": ["Monat"] });
    editor.run("insert.pivotTable", &made)?;
    for order in ["asc", "desc", "none"] {
        let sort = json!({ "field": "Monat", "order": order });
        editor.run("pivot.sort", &sort)?;
        let told = editor.run("pivot.fields", &json!({}))?;
        assert_eq!(told["value"]["rows"][0]["sort"], order);
    }
    Ok(())
}

#[test]
fn grouped_dates_name_their_months_in_german() -> Result<(), String> {
    let rows = [
        ("15.05.2026", "1"),
        ("03.03.2026", "4"),
        ("24.12.2026", "2"),
    ];
    let group = [("pivot.group", r#"{"field":"Monat","by":"months"}"#)];
    assert_eq!(summed("de", &rows, &group)?, ["Mrz", "Mai", "Dez"]);
    Ok(())
}

#[test]
fn the_tab_knows_how_the_report_is_laid_out() -> Result<(), String> {
    let mut editor = Editor::open("blank.xlsx", BLANK, None)?;
    for (cell, text) in [("A1", "Ort"), ("B1", "Zahl"), ("A2", "Kiel"), ("B2", "3")] {
        editor.run("edit.goTo", &json!({ "reference": cell }))?;
        editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
    }
    let values = json!([{ "field": "Zahl", "func": "sum" }]);
    let made = json!({ "source": "A1:B2", "destination": "D1", "rows": ["Ort"], "values": values });
    editor.run("insert.pivotTable", &made)?;
    editor.run("edit.goTo", &json!({ "reference": "D2" }))?;
    let choices = [
        (
            "pivot.subtotals",
            "mode",
            "subtotals",
            vec!["none", "top", "bottom"],
        ),
        (
            "pivot.grandTotals",
            "mode",
            "grandTotals",
            vec!["off", "rows", "columns", "on"],
        ),
        (
            "pivot.reportLayout",
            "layout",
            "layout",
            vec!["outline", "tabular", "compact"],
        ),
        (
            "pivot.style",
            "style",
            "style",
            vec!["PivotStyleMedium3", "PivotStyleDark2"],
        ),
    ];
    for (id, param, told, values) in choices {
        for value in values {
            editor.run(id, &json!({ param: value }))?;
            assert_eq!(editor.status()["pivot"][told], value, "{id}");
        }
    }
    Ok(())
}

#[test]
fn what_is_chosen_for_a_report_is_still_there_after_saving() -> Result<(), String> {
    let mut editor = Editor::open("blank.xlsx", BLANK, None)?;
    let rows = [
        ["Ort", "Art", "Zahl"],
        ["Kiel", "Boot", "3"],
        ["Bonn", "Kahn", "4"],
        ["Kiel", "Kahn", "5"],
    ];
    for (at, row) in rows.iter().enumerate() {
        for (column, text) in ["A", "B", "C"].iter().zip(row) {
            let cell = format!("{column}{}", at + 1);
            editor.run("cell.set", &json!({ "cell": cell, "input": text }))?;
        }
    }
    let values = json!([{ "field": "Zahl", "func": "average" }]);
    let made =
        json!({ "source": "A1:C4", "destination": "E3", "rows": ["Ort", "Art"], "values": values });
    editor.run("insert.pivotTable", &made)?;
    editor.run("edit.goTo", &json!({ "reference": "E4" }))?;
    for (id, params) in [
        ("pivot.reportLayout", json!({ "layout": "outline" })),
        ("pivot.subtotals", json!({ "mode": "bottom" })),
        ("pivot.grandTotals", json!({ "mode": "rows" })),
        ("pivot.style", json!({ "style": "PivotStyleDark2" })),
        ("pivot.sort", json!({ "field": "Ort", "order": "desc" })),
        (
            "pivot.valueSettings",
            json!({ "field": "Zahl", "showAs": "percentOfGrandTotal" }),
        ),
    ] {
        editor
            .run(id, &params)
            .map_err(|told| format!("{id}: {told}"))?;
    }
    let now = |editor: &mut Editor| -> Result<_, String> {
        let fields = editor.run("pivot.fields", &json!({}))?["value"].take();
        Ok((editor.status()["pivot"].take(), fields))
    };
    let before = now(&mut editor)?;
    let mut again = Editor::open("blank.xlsx", &editor.save("blank.xlsx")?, None)?;
    again.run("edit.goTo", &json!({ "reference": "E4" }))?;
    assert_eq!(now(&mut again)?, before);
    Ok(())
}
