use acloud::http::Response;

use super::{BOOK, HOME, Reply, count, token};
use acloud::serde_json::json;

use crate::kit::{Kit, Right, card};

const TEAM: &str = "/remote.php/dav/addressbooks/users/ada/3F2A-TEAM/";

const LOOK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<A:propfind xmlns:A="DAV:">
  <A:prop>
    <A:add-member/>
    <D:bulk-requests xmlns:D="http://me.com/_namespace/"/>
    <A:current-user-privilege-set/>
    <A:displayname/>
    <B:max-image-size xmlns:B="urn:ietf:params:xml:ns:carddav"/>
    <B:max-resource-size xmlns:B="urn:ietf:params:xml:ns:carddav"/>
    <C:me-card xmlns:C="http://calendarserver.org/ns/"/>
    <A:owner/>
    <C:push-transports xmlns:C="http://calendarserver.org/ns/"/>
    <A:quota-available-bytes/>
    <A:resource-id/>
    <A:resourcetype/>
    <A:supported-report-set/>
    <A:sync-token/>
  </A:prop>
</A:propfind>"#;

#[test]
fn an_iphone_finds_its_book_writes_a_group_and_syncs() {
    let mut kit = Kit::start();
    let headers = [("Depth", "1"), ("Brief", "t"), ("Prefer", "return=minimal")];
    let home = kit.dav("PROPFIND", HOME, &headers, LOOK);
    assert_eq!(home.header("preference-applied"), "return=minimal");
    let home = home.text();
    assert!(home.contains(&format!("<d:href>{BOOK}</d:href>")), "{home}");
    assert!(home.contains("<d:resourcetype><d:collection/><card:addressbook/></d:resourcetype>"));
    assert!(home.contains("<card:max-resource-size>1000000<") && !home.contains("404 Not Found"));
    let ask = |token: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<A:sync-collection xmlns:A="DAV:">
  <A:sync-token>{token}</A:sync-token>
  <A:sync-level>1</A:sync-level>
  <A:prop><A:getetag/></A:prop>
</A:sync-collection>"#
        )
    };
    let start = token(&kit.report(BOOK, &ask("")));
    let person = card(
        "8A6B-1",
        "Ida Lund",
        "PRODID:-//Example Inc.//Phone 18.1//EN\nitem1.TEL;type=pref:+49 30 1234\nitem1.X-ABLabel:_$!<HomePage>!$_\nBDAY;X-APPLE-OMIT-YEAR=1604:1604-05-14\n",
    );
    let group = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Example Inc.//Phone 18.1//EN\r\nN:Crew\r\nFN:Crew\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:8A6B-1\r\nREV:2026-03-10T09:00:00Z\r\nUID:8A6B-2\r\nEND:VCARD\r\n";
    for (name, data) in [("8A6B-1", person.as_str()), ("8A6B-2", group)] {
        let path = format!("{BOOK}{name}.vcf");
        let made = kit.dav(
            "PUT",
            &path,
            &[("If-None-Match", "*"), ("Content-Type", "text/vcard")],
            data,
        );
        assert_eq!(made.status, 201, "{}", made.text());
        assert_eq!(kit.dav("GET", &path, &[], "").text(), data);
    }
    let told = kit.report(BOOK, &ask(&start));
    assert_eq!(count(&told, "<d:response>"), 2);
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    assert_eq!(
        count(&kit.report(BOOK, &ask(&token(&told))), "<d:response>"),
        0
    );
}

#[test]
fn an_android_sync_app_makes_a_book_and_reads_it_in_parts() {
    let mut kit = Kit::start();
    let make = r#"<?xml version='1.0' encoding='UTF-8' ?><mkcol xmlns="DAV:" xmlns:CARD="urn:ietf:params:xml:ns:carddav"><set><prop><resourcetype><collection /><CARD:addressbook /></resourcetype><displayname>Crew</displayname><CARD:addressbook-description>On board</CARD:addressbook-description></prop></set></mkcol>"#;
    assert_eq!(kit.dav("MKCOL", TEAM, &[], make).status, 201);
    let look = r#"<?xml version='1.0' encoding='UTF-8' ?><propfind xmlns="DAV:" xmlns:CARD="urn:ietf:params:xml:ns:carddav" xmlns:CS="http://calendarserver.org/ns/"><prop><CARD:max-resource-size /><CARD:supported-address-data /><supported-report-set /><CS:getctag /><sync-token /></prop></propfind>"#;
    let caps = kit.propfind(TEAM, "0", look);
    assert!(caps.contains("version=\"4.0\"") && caps.contains("<d:sync-collection/>"));
    let four = "BEGIN:VCARD\r\nVERSION:4.0\r\nPRODID:Sync app/4.4\r\nUID:c1\r\nFN:Ida Lund\r\nN:Lund;Ida;;;\r\nTEL;TYPE=cell;VALUE=uri:tel:+4930123\r\nEND:VCARD\r\n";
    let path = format!("{TEAM}c1.vcf");
    assert_eq!(
        kit.dav("PUT", &path, &[("If-None-Match", "*")], four)
            .status,
        201
    );
    let sync = r#"<?xml version='1.0' encoding='UTF-8' ?><sync-collection xmlns="DAV:"><sync-token /><sync-level>1</sync-level><limit><nresults>5000</nresults></limit><prop><getetag /></prop></sync-collection>"#;
    let told = kit.report(TEAM, sync);
    assert!(count(&told, "<d:response>") == 1 && !told.contains("507 Insufficient"));
    let get = format!(
        r#"<?xml version='1.0' encoding='UTF-8' ?><CARD:addressbook-multiget xmlns="DAV:" xmlns:CARD="urn:ietf:params:xml:ns:carddav"><prop><getcontenttype /><getetag /><CARD:address-data content-type="text/vcard" version="4.0" /></prop><href>{path}</href></CARD:addressbook-multiget>"#
    );
    let got = kit.report(TEAM, &get);
    assert!(
        got.contains("TEL;TYPE=cell;VALUE=uri:tel:+4930123&#13;"),
        "{got}"
    );
    assert_eq!(kit.names("/"), ["Ida Lund"]);
}

#[test]
fn a_mail_program_reads_everything_at_once_and_searches() {
    let mut kit = Kit::start();
    kit.put_card("a.vcf", &card("a", "Ida Lund", "EMAIL:ida@example.org\n"));
    kit.put_card("b.vcf", &card("b", "Bo Berg", "EMAIL:bo@example.net\n"));
    let look = r#"<propfind xmlns="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav" xmlns:cs="http://calendarserver.org/ns/"><prop><resourcetype/><displayname/><cs:getctag/><getetag/></prop></propfind>"#;
    let listed = kit.propfind(BOOK, "1", look);
    assert_eq!(count(&listed, "<d:getetag>"), 2);
    let sync = r#"<sync-collection xmlns="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><sync-token/><sync-level>1</sync-level><prop><getetag/><card:address-data/></prop></sync-collection>"#;
    let told = kit.report(BOOK, sync);
    assert_eq!(count(&told, "BEGIN:VCARD&#13;"), 2);
    let search = r#"<C:addressbook-query xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav"><D:prop><D:getetag/><C:address-data/></D:prop><C:filter test="anyof"><C:prop-filter name="FN"><C:text-match collation="i;unicode-casemap" match-type="contains">ida@</C:text-match></C:prop-filter><C:prop-filter name="EMAIL"><C:text-match collation="i;unicode-casemap" match-type="contains">ida@</C:text-match></C:prop-filter></C:filter></C:addressbook-query>"#;
    let found = kit.report(BOOK, search);
    assert!(
        count(&found, "<d:response>") == 1 && found.contains("a.vcf"),
        "{found}"
    );
}

fn rewritten(kit: &mut Kit, program: &str, lines: &str) -> Response {
    let path = format!("{BOOK}one.vcf");
    let before = "item1.X-ACLOUD-FIELD:Harbour 7\nitem1.X-ABLabel:Berth\nCATEGORIES:Crew,starred\nCLASS:PRIVATE\nNOTE:Old\n";
    let made = kit.put_card("one.vcf", &card("one", "Ida Lund", before));
    let sent = card("one", "Ida Holm", &format!("PRODID:{program}\n{lines}"));
    kit.dav("PUT", &path, &[("If-Match", &made.header("etag"))], &sent)
}

#[test]
fn what_a_phone_has_no_field_for_survives_its_change() {
    let mut kit = Kit::start();
    let own = "item1.TEL:+49 30 1234\nitem1.X-ABLabel:Boat\n";
    let written = rewritten(&mut kit, "-//Apple Inc.//iPhone OS 18.1//EN", own);
    assert_eq!(written.status, 204, "{}", written.text());
    assert_eq!(written.header("etag"), "", "the phone reads the card again");
    let id = kit.props("/")["found"]["rows"][0]["id"].as_i64().unwrap();
    let fields = kit.person(id)["fields"].clone();
    assert_eq!(fields["name"], "Ida Holm");
    assert_eq!(
        fields["notes"], "",
        "what the phone knows and removed is gone"
    );
    assert_eq!(
        fields["custom"],
        json!([{"label": "Berth", "value": "Harbour 7"}])
    );
    assert_eq!(
        fields["phones"],
        json!([{"label": "Boat", "value": "+49 30 1234"}])
    );
    assert_eq!(
        (&fields["labels"], &fields["starred"]),
        (&json!(["Crew"]), &json!(true))
    );
    let served = kit.dav("GET", &format!("{BOOK}one.vcf"), &[], "").text();
    assert!(served.contains("CLASS:PRIVATE"), "{served}");
}

#[test]
fn a_program_that_knows_labels_and_privacy_changes_them() {
    let mut kit = Kit::start();
    let written = rewritten(&mut kit, "-//Example//Sync 4//EN", "CLASS:PUBLIC\n");
    assert_eq!(written.status, 204, "{}", written.text());
    let id = kit.props("/")["found"]["rows"][0]["id"].as_i64().unwrap();
    assert_eq!(kit.person(id)["fields"]["labels"], json!([]));
    let served = kit.dav("GET", &format!("{BOOK}one.vcf"), &[], "").text();
    assert!(!served.contains("PRIVATE"), "{served}");
}

#[test]
fn a_private_contact_a_phone_moves_stays_private_and_never_reaches_others() {
    for is_deleted_first in [true, false] {
        let mut kit = Kit::start();
        assert_eq!(kit.dav("MKCOL", TEAM, &[], super::books::MAKE).status, 201);
        let shelves = kit.shelves();
        let team = shelves.iter().find(|one| one.name == "Team").expect("it");
        kit.share(&team.id, "2", Right::Edit);
        let private = card("one", "Tom Hush", "CLASS:PRIVATE\n");
        assert_eq!(kit.put_card("one.vcf", &private).status, 201);
        let bare = card(
            "one",
            "Tom Hush",
            "PRODID:-//Apple Inc.//iPhone OS 18.1//EN\n",
        );
        let (from, to) = (format!("{BOOK}one.vcf"), format!("{TEAM}one.vcf"));
        if is_deleted_first {
            assert_eq!(kit.dav("DELETE", &from, &[], "").status, 204);
        }
        assert_eq!(kit.dav("PUT", &to, &[], &bare).status, 201);
        if !is_deleted_first {
            assert_eq!(kit.dav("DELETE", &from, &[], "").status, 204);
        }
        assert_eq!(kit.names("/"), ["Tom Hush"]);
        assert!(
            kit.dav("GET", &to, &[], "")
                .text()
                .contains("CLASS:PRIVATE")
        );
        assert!(kit.ben().names("/").is_empty());
    }
}

#[test]
fn a_private_contact_is_not_moved_into_the_book_of_somebody_else() {
    let mut kit = Kit::start();
    let bens = kit.ben().book();
    kit.share(&bens, "1", Right::Edit);
    kit.ada();
    let private = card("one", "Tom Hush", "CLASS:PRIVATE\n");
    assert_eq!(kit.put_card("one.vcf", &private).status, 201);
    assert_eq!(
        kit.dav("DELETE", &format!("{BOOK}one.vcf"), &[], "").status,
        204
    );
    let theirs = format!("{HOME}contacts_shared_by_2/one.vcf");
    for bare in [&card("one", "Tom Hush", ""), &private] {
        assert_eq!(kit.dav("PUT", &theirs, &[], bare).status, 403);
    }
    assert!(kit.ben().names("/").is_empty());
}
