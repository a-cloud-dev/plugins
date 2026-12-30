use acloud::host::SettingValue;
use acloud::pages::Answer;

use crate::kit::Desk;

const FOUND: &str = "@article{a, title={Tides}}";

fn path(project: i64, doi: &str) -> String {
    format!("/projects/{project}/doi?q={doi}")
}

#[test]
fn a_source_is_asked_for_only_after_the_administrator_said_yes() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.app.stand_ins().answer("https://doi.org/", 200, FOUND);
    let asked = path(project, "10.1000/tides.1");
    assert!(matches!(desk.get(&asked), Answer::Invalid(_)));
    assert_eq!(desk.app.stand_ins().requests.len(), 0);
    let shown = desk.props(&format!("/projects/{project}"));
    assert_eq!(shown["has_doi"], false);
    desk.app
        .set_setting("sources_by_doi", SettingValue::Boolean(true));
    assert_eq!(desk.data(&asked), FOUND);
    assert_eq!(desk.app.stand_ins().requests.len(), 1);
}

#[test]
fn only_a_doi_leaves_the_house() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    desk.app
        .set_setting("sources_by_doi", SettingValue::Boolean(true));
    desk.app
        .stand_ins()
        .answer("https://doi.org/", 200, "<html>no</html>");
    for wrong in [
        "",
        "tides",
        "10.1/x",
        "10.1000/",
        "10.1000/a%20b",
        "10.1000/../x",
    ] {
        let answer = desk.get(&path(project, wrong));
        assert!(matches!(answer, Answer::Invalid(_)), "{wrong}: {answer:?}");
    }
    assert_eq!(desk.app.stand_ins().requests.len(), 0);
    let page = desk.get(&path(project, "10.1000/x"));
    assert!(matches!(page, Answer::Invalid(_)), "{page:?}");
}
