use super::{BOOK, HOME, Reply, count};
use crate::kit::{Kit, card};

pub const MAKE: &str = r#"<d:mkcol xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:carddav"><d:set><d:prop><d:resourcetype><d:collection/><c:addressbook/></d:resourcetype><d:displayname>Team</d:displayname><c:addressbook-description>All hands</c:addressbook-description></d:prop></d:set></d:mkcol>"#;
const LOOK: &str = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:carddav"><d:prop><d:displayname/><c:addressbook-description/></d:prop></d:propfind>"#;
const CHANGE: &str = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:carddav"><d:set><d:prop><d:displayname>Crew</d:displayname></d:prop></d:set><d:remove><d:prop><c:addressbook-description/></d:prop></d:remove></d:propertyupdate>"#;

#[test]
fn a_book_is_made_changed_and_removed() {
    let mut kit = Kit::start();
    let team = format!("{HOME}team/");
    let made = kit.dav("MKCOL", &team, &[], MAKE);
    assert_eq!(made.status, 201, "{}", made.text());
    assert_eq!(kit.dav("MKCOL", &team, &[], MAKE).status, 405);
    let look = kit.propfind(&team, "0", LOOK);
    assert!(look.contains("<d:displayname>Team</d:displayname>") && look.contains("All hands"));
    let bad = CHANGE.replace(
        "<d:displayname>Crew</d:displayname>",
        "<d:getetag>x</d:getetag>",
    );
    let refused = kit.dav("PROPPATCH", &team, &[], &bad).text();
    assert!(
        refused.contains("403 Forbidden") && refused.contains("424"),
        "{refused}"
    );
    assert!(kit.propfind(&team, "0", LOOK).contains("All hands"));
    let changed = kit.dav("PROPPATCH", &team, &[], CHANGE);
    assert!(changed.status == 207 && changed.text().contains("200 OK"));
    let look = kit.propfind(&team, "0", LOOK);
    assert!(look.contains("<d:displayname>Crew</d:displayname>") && look.contains("404 Not Found"));
    assert_eq!(kit.shelves().len(), 2);
    assert_eq!(kit.dav("DELETE", &team, &[], "").status, 204);
    assert_eq!(kit.dav("DELETE", BOOK, &[], "").status, 403);
    assert_eq!(kit.dav("DELETE", HOME, &[], "").status, 405);
}

#[test]
fn only_address_books_are_made_and_only_below_the_home() {
    let mut kit = Kit::start();
    let status = |kit: &mut Kit, path: &str, body: &str| {
        kit.dav("MKCOL", &format!("{HOME}{path}"), &[], body).status
    };
    assert_eq!(status(&mut kit, "plain/", ""), 403);
    assert_eq!(status(&mut kit, "a/b/", MAKE), 405);
    assert_eq!(status(&mut kit, "x_shared_by_ben/", MAKE), 403);
    assert_eq!(status(&mut kit, &"n".repeat(300), MAKE), 403);
    for at in 1..100 {
        assert_eq!(status(&mut kit, &format!("c{at}/"), MAKE), 201);
    }
    assert_eq!(status(&mut kit, "more/", MAKE), 507);
    let home = kit.propfind(HOME, "1", "");
    assert_eq!(count(&home, "<card:addressbook/>"), 100);
}

#[test]
fn the_ctag_moves_with_every_change() {
    let mut kit = Kit::start();
    let ask = r#"<d:propfind xmlns:d="DAV:" xmlns:cs="http://calendarserver.org/ns/"><d:prop><cs:getctag/></d:prop></d:propfind>"#;
    let mut seen = vec![kit.propfind(BOOK, "0", ask)];
    for name in ["a", "b"] {
        kit.put_card(&format!("{name}.vcf"), &card(name, "Ida Lund", ""));
        seen.push(kit.propfind(BOOK, "0", ask));
    }
    kit.dav("DELETE", &format!("{BOOK}a.vcf"), &[], "");
    seen.push(kit.propfind(BOOK, "0", ask));
    assert!(seen.windows(2).all(|pair| pair[0] != pair[1]));
    assert!(seen[3].contains("sync/3"));
}
