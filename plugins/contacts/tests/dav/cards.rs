use acloud::serve::Served;

use super::{BENS, BOOK, HOME, Reply, count, sync, token};
use crate::kit::{Kit, Right, card};

#[test]
fn a_card_is_stored_and_served_as_it_was_sent() {
    let mut kit = Kit::start();
    let path = format!("{BOOK}one.vcf");
    let data = card(
        "one",
        "Ida Lund",
        "X-ODD;Q=\"a;b\":1\\,2\nPHOTO;ENCODING=b:QUJD\n",
    );
    let made = kit.put_card("one.vcf", &data);
    assert_eq!(made.status, 201, "{}", made.text());
    let etag = made.header("etag");
    let served = kit.dav("GET", &path, &[], "");
    assert_eq!(served.text(), data);
    assert_eq!(served.header("content-type"), "text/vcard; charset=utf-8");
    assert_eq!(served.header("etag"), etag);
    assert!(served.header("last-modified").ends_with(" GMT"));
    let head = kit.dav("HEAD", &path, &[], "");
    assert!(head.body.is_empty() && head.header("etag") == etag);
    let same = kit.dav("GET", &path, &[("If-None-Match", &etag)], "");
    assert!(same.status == 304 && same.body.is_empty());
    assert_eq!(kit.names("/"), ["Ida Lund"]);
}

#[test]
fn what_the_app_writes_reaches_a_phone_and_back() {
    let mut kit = Kit::start();
    let id = kit.create(acloud::serde_json::json!({"name": "Ida Lund", "notes": "Boat"}));
    let listed = kit.propfind(BOOK, "1", "");
    let (_, cards) = listed.split_once("</d:response>").expect("a card");
    let path = super::between(cards, "<d:href>", "</d:href>").to_owned();
    let held = kit.dav("GET", &path, &[], "");
    let newer = held.text().replace("NOTE:Boat", "NOTE:Harbour");
    let written = kit.dav("PUT", &path, &[("If-Match", &held.header("etag"))], &newer);
    assert_eq!(written.status, 204, "{}", written.text());
    assert_eq!(kit.person(id)["fields"]["notes"], "Harbour");
}

#[test]
fn a_stale_phone_writes_nothing_over() {
    let mut kit = Kit::start();
    let path = format!("{BOOK}one.vcf");
    let data = card("one", "Ida Lund", "");
    let absent = kit.dav("PUT", &path, &[("If-Match", "*")], &data);
    assert_eq!(absent.status, 412);
    let etag = kit.put_card("one.vcf", &data).header("etag");
    let before = token(&kit.report(BOOK, &sync("")));
    let newer = card("one", "Ida Holm", "");
    for guard in [("If-Match", "\"stale\""), ("If-None-Match", "*")] {
        assert_eq!(kit.dav("PUT", &path, &[guard], &newer).status, 412);
    }
    let stale = [("If-Match", "\"stale\"")];
    assert_eq!(kit.dav("DELETE", &path, &stale, "").status, 412);
    assert_eq!(token(&kit.report(BOOK, &sync(""))), before);
    let updated = kit.dav("PUT", &path, &[("If-Match", &etag)], &newer);
    assert_eq!(updated.status, 204);
    let fresh = updated.header("etag");
    assert_ne!(fresh, etag);
    assert_eq!(
        kit.dav("DELETE", &path, &[("If-Match", &fresh)], "").status,
        204
    );
    assert_eq!(kit.dav("GET", &path, &[], "").status, 404);
    assert_eq!(kit.dav("DELETE", &path, &[], "").status, 404);
}

#[test]
fn what_is_no_contact_is_refused() {
    let mut kit = Kit::start();
    let data = card("same", "Ida Lund", "");
    assert_eq!(kit.put_card("a.vcf", &data).status, 201);
    let clash = kit.put_card("b.vcf", &data);
    assert_eq!(clash.status, 409);
    assert!(clash.text().contains("<card:no-uid-conflict/>"));
    for bad in [
        "",
        "not a card",
        "BEGIN:VCARD\r\nFN:Ida\r\n",
        "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n",
    ] {
        let refused = kit.put_card("c.vcf", bad);
        assert_eq!(refused.status, 400, "{bad}");
        assert!(refused.text().contains("<card:valid-address-data/>"));
    }
    let endless = "u".repeat(1001);
    let refused = kit.put_card("d.vcf", &card(&endless, "Ida Lund", ""));
    assert_eq!(refused.status, 400);
    let huge = card(
        "huge",
        "Ida Lund",
        &"NOTE:aaaaaaaaaaaaaaaaaaaaaaaaaaaa\n".repeat(32_000),
    );
    assert_eq!(kit.put_card("huge.vcf", &huge).status, 413);
    assert_eq!(
        kit.dav("PUT", &format!("{HOME}none/x.vcf"), &[], &data)
            .status,
        404
    );
    assert_eq!(kit.dav("PUT", BOOK, &[], &data).status, 405);
    assert_eq!(kit.dav("GET", BOOK, &[], "").status, 405);
}

#[test]
fn a_card_without_a_uid_gets_one_and_the_phone_reads_it_again() {
    let mut kit = Kit::start();
    let data = card("x", "Ida Lund", "").replace("UID:x\r\n", "");
    let made = kit.put_card("one.vcf", &data);
    assert_eq!((made.status, made.header("etag")), (201, String::new()));
    let served = kit.dav("GET", &format!("{BOOK}one.vcf"), &[], "").text();
    assert_eq!(count(&served, "\r\nUID:"), 1, "{served}");
    assert_eq!(kit.names("/"), ["Ida Lund"]);
}

#[test]
fn a_card_with_a_photo_of_nearly_a_megabyte_comes_back() {
    let mut kit = Kit::start();
    let photo = format!("PHOTO;ENCODING=b;TYPE=JPEG:{}\n", "A".repeat(900_000));
    let data = card("large", "Ida Lund", &photo);
    assert_eq!(kit.put_card("large.vcf", &data).status, 201);
    let path = format!("{BOOK}large.vcf");
    assert!(kit.dav("GET", &path, &[], "").text() == data);
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    let small = card("large", "Ida Holm", "");
    assert_eq!(kit.put_card("large.vcf", &small).status, 204);
    assert_eq!(kit.dav("GET", &path, &[], "").text(), small);
}

#[test]
fn nobody_reaches_the_book_of_someone_else() {
    let mut kit = Kit::start();
    let data = card("secret", "Ida Lund", "");
    kit.put_card("s.vcf", &data);
    kit.ben();
    let bens = |path: &str| path.replace("/ada/", "/ben/");
    for path in [format!("{BOOK}s.vcf"), BOOK.to_owned(), HOME.to_owned()] {
        let foreign = super::ask(&mut kit.app, ("GET", &path), &[], b"");
        assert_eq!(foreign.status, 404, "{path}");
        let look = [("depth", "0")];
        let foreign = super::ask(&mut kit.app, ("PROPFIND", &path), &look, b"");
        assert_eq!(foreign.status, 404, "{path}");
    }
    let own = bens(&format!("{BOOK}s.vcf"));
    assert_eq!(kit.dav("GET", &own, &[], "").status, 404);
    assert_eq!(kit.dav("PUT", &own, &[], &data).status, 201);
}

#[test]
fn a_shared_book_shows_no_private_card_and_keeps_to_its_right() {
    let mut kit = Kit::start();
    kit.put_card("open.vcf", &card("open", "Ida Lund", ""));
    kit.put_card("own.vcf", &card("own", "Dr. Berg", "CLASS:PRIVATE\n"));
    let book = kit.book();
    kit.share(&book, "2", Right::View);
    kit.ben();
    let shared = format!("{BENS}contacts_shared_by_1/");
    let home = kit.propfind(BENS, "1", "");
    assert!(
        home.contains(&shared) && home.contains("Contacts (Ada Berg)"),
        "{home}"
    );
    let listed = kit.propfind(&shared, "1", "");
    assert!(listed.contains("open.vcf") && !listed.contains("own.vcf"));
    let all = kit.report(&shared, &sync(""));
    assert_eq!(count(&all, "<d:response>"), 1);
    assert_eq!(
        kit.dav("GET", &format!("{shared}own.vcf"), &[], "").status,
        404
    );
    let write = card("open", "Ida Holm", "");
    let path = format!("{shared}open.vcf");
    assert_eq!(kit.dav("PUT", &path, &[], &write).status, 403);
    assert_eq!(kit.dav("DELETE", &path, &[], "").status, 403);
    kit.ada().share(&book, "2", Right::Edit);
    kit.ben();
    assert_eq!(kit.dav("PUT", &path, &[], &write).status, 204);
    let hidden = card("own", "Dr. Berg", "");
    assert_eq!(
        kit.dav("PUT", &format!("{shared}own.vcf"), &[], &hidden)
            .status,
        403
    );
    kit.ada();
    let closed = card("open", "Ida Holm", "CLASS:PRIVATE\n");
    assert_eq!(kit.put_card("open.vcf", &closed).status, 204);
    kit.ben();
    let delta = kit.report(&shared, &sync(&token(&all)));
    assert_eq!(count(&delta, "404 Not Found"), 1, "{delta}");
    assert_eq!(kit.dav("DELETE", &shared, &[], "").status, 204);
    assert!(!kit.propfind(BENS, "1", "").contains("shared_by"));
}

#[test]
fn a_reader_hears_once_of_a_card_that_turned_private_and_never_of_others() {
    let mut kit = Kit::start();
    kit.put_card("open.vcf", &card("open", "Ida Lund", ""));
    let book = kit.book();
    kit.share(&book, "2", Right::View);
    let shared = format!("{BENS}contacts_shared_by_1/");
    let mut place = token(&kit.ben().report(&shared, &sync("")));
    let mut news = |kit: &mut Kit| {
        let news = kit.ben().report(&shared, &sync(&place));
        place = token(&news);
        kit.ada();
        news
    };
    kit.ada();
    kit.put_card("own.vcf", &card("own", "Dr. Berg", "CLASS:PRIVATE\n"));
    assert_eq!(count(&news(&mut kit), "<d:response>"), 0);
    kit.dav("DELETE", &format!("{BOOK}own.vcf"), &[], "");
    assert_eq!(count(&news(&mut kit), "<d:response>"), 0);
    kit.put_card("open.vcf", &card("open", "Ida Lund", "CLASS:PRIVATE\n"));
    assert_eq!(count(&news(&mut kit), "404 Not Found"), 1);
    kit.put_card("open.vcf", &card("open", "Ida Holm", "CLASS:PRIVATE\n"));
    assert_eq!(count(&news(&mut kit), "<d:response>"), 0);
    let own = kit.report(BOOK, &sync(""));
    assert_eq!(count(&own, "open.vcf"), 1);
    kit.put_card("open.vcf", &card("open", "Ida Holm", "CLASS:PUBLIC\n"));
    let back = news(&mut kit);
    assert_eq!((count(&back, "open.vcf"), count(&back, "404")), (1, 0));
}

#[test]
fn cards_are_copied_and_moved_between_own_books() {
    let mut kit = Kit::start();
    let team = format!("{HOME}team/");
    assert_eq!(kit.dav("MKCOL", &team, &[], super::books::MAKE).status, 201);
    kit.put_card("a.vcf", &card("a", "Ida Lund", ""));
    let here = token(&kit.report(BOOK, &sync("")));
    let there = token(&kit.report(&team, &sync("")));
    let (from, to) = (format!("{BOOK}a.vcf"), format!("{team}a.vcf"));
    let copied = kit.dav("COPY", &from, &[("Destination", &to)], "");
    assert_eq!(copied.status, 201, "{}", copied.text());
    let refused = [("Destination", to.as_str()), ("Overwrite", "F")];
    assert_eq!(kit.dav("MOVE", &from, &refused, "").status, 412);
    let far = format!("https://cloud.example.org{to}");
    let moved = kit.dav("MOVE", &from, &[("Destination", &far)], "");
    assert_eq!(moved.status, 204, "{}", moved.text());
    let left = kit.report(BOOK, &sync(&here));
    assert_eq!(count(&left, "404 Not Found"), 1, "{left}");
    let reached = kit.report(&team, &sync(&there));
    assert_eq!(count(&reached, "<d:response>"), 1);
    assert!(reached.contains(&moved.header("etag")));
    let bens = format!("{BENS}contacts/a.vcf");
    let status = |kit: &mut Kit, to: &str| {
        kit.dav(
            "MOVE",
            &format!("{HOME}team/a.vcf"),
            &[("Destination", to)],
            "",
        )
        .status
    };
    assert_eq!(status(&mut kit, &bens), 403);
    assert_eq!(status(&mut kit, &format!("{HOME}none/a.vcf")), 409);
    assert_eq!(status(&mut kit, &to), 403);
    assert_eq!(status(&mut kit, &format!("{team}b.vcf")), 201);
    assert_eq!(kit.dav("MOVE", &to, &[], "").status, 400);
    assert_eq!(kit.dav("GET", &to, &[], "").status, 404);
}

#[test]
fn a_card_the_server_took_for_a_file_is_stored_and_a_huge_one_is_refused() {
    let mut kit = Kit::start();
    let mut send = |name: &str, data: Vec<u8>| {
        let upload = kit.app.run(|| {
            let blob = acloud::blobs::store(name, "image/jpeg", &data)?;
            blob.keep()?;
            Ok(blob)
        });
        let asked = Served::handed(
            "PUT".to_owned(),
            format!("{BOOK}{name}"),
            String::new(),
            Vec::new(),
            (Vec::new(), Some(upload.expect("a blob"))),
        );
        kit.app.served(asked).expect("an answer").status
    };
    let data = card("a", "Ida Lund", &format!("NOTE:{}", "a".repeat(100_000)));
    assert_eq!(send("a.vcf", data.clone().into_bytes()), 201);
    assert_eq!(send("b.vcf", vec![b'a'; 1_100_000]), 413);
    let stored = kit.dav("GET", &format!("{BOOK}a.vcf"), &[], "");
    assert_eq!(stored.text(), data);
}
