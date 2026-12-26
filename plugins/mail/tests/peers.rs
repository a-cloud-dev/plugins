use std::cell::RefCell;
use std::rc::Rc;

use acloud::prelude::*;
use acloud::serde_json::json;
use mail::contacts::Person;

use crate::kit::{Post, letter};

const LEAVE: &str = "Offers. To leave: https://example.net/unsubscribe";

#[test]
fn people_of_the_address_books_are_suggested_too() {
    let mut post = Post::start();
    post.arrive("lena@example.com", "Boat", "Hi");
    let alone = Post::told(post.get("/suggest?text=len"));
    assert_eq!(alone.as_array().map(Vec::len), Some(1));

    let find = |(words, _): (String, u32)| {
        assert_eq!(words, "len");
        let person = |name: &str, address: &str| Person {
            name: name.to_owned(),
            address: address.to_owned(),
        };
        Ok(vec![
            person("Lena Park", "Lena@example.com"),
            person("Lenny Moss", "moss@example.net"),
        ])
    };
    post.app.stand_ins().peer("contacts::find", find);
    let found = Post::told(post.get("/suggest?text=len"));
    assert_eq!(found.as_array().map(Vec::len), Some(2));
    assert_eq!(
        found[1],
        json!({"name": "Lenny Moss", "address": "moss@example.net"})
    );
}

#[test]
fn mail_of_somebody_in_an_address_book_stays_in_the_first_tab() {
    let mut post = Post::start();
    post.page("/");
    let asked: Rc<RefCell<Vec<Vec<String>>>> = Rc::default();
    let heard = Rc::clone(&asked);
    let known = move |(addresses,): (Vec<String>,)| {
        heard.borrow_mut().push(addresses.clone());
        let held = |one: &String| one == "newsletter@example.net";
        Ok(addresses.into_iter().filter(held).collect::<Vec<_>>())
    };
    post.app.stand_ins().peer("contacts::known", known);
    post.arrive("newsletter@example.net", "Tents", LEAVE);
    post.arrive("offers@example.com", "Boots", LEAVE);
    post.ask("/index", json!({}));

    assert_eq!(post.subjects("/"), ["Tents"]);
    assert_eq!(post.subjects("/?in=category:promotions"), ["Boots"]);
    assert_eq!(asked.borrow().len(), 1);
    assert_eq!(asked.borrow()[0].len(), 2);
}

#[test]
fn a_contacts_app_that_fails_stops_nothing() {
    let mut post = Post::start();
    post.page("/");
    let mut held = post.app.stand_ins();
    held.peer("contacts::known", |_: (Vec<String>,)| {
        Err::<Vec<String>, _>(Error::denied())
    });
    held.peer("contacts::find", |_: (String, u32)| {
        Err::<Vec<Person>, _>(Error::denied())
    });
    drop(held);
    post.arrive("newsletter@example.net", "Tents", LEAVE);

    assert_eq!(post.subjects("/?in=category:promotions"), ["Tents"]);
    let found = Post::told(post.get("/suggest?text=news"));
    assert_eq!(found[0]["address"], "newsletter@example.net");
}

type Told = Rc<RefCell<Vec<String>>>;

fn listening(post: &mut Post) -> Told {
    let told = Told::default();
    let mut held = post.app.stand_ins();
    held.peer("contacts::known", |(all,): (Vec<String>,)| Ok(all));
    let heard = Rc::clone(&told);
    held.peer("contacts::wrote", move |(to,): (Vec<Person>,)| {
        let to: Vec<String> = to
            .iter()
            .map(|one| format!("{} <{}>", one.name, one.address))
            .collect();
        heard.borrow_mut().push(format!("wrote {}", to.join(", ")));
        Ok(())
    });
    let heard = Rc::clone(&told);
    held.peer("contacts::heard", move |(who, text): (String, String)| {
        heard.borrow_mut().push(format!("heard {who}: {text}"));
        Ok(())
    });
    drop(held);
    told
}

#[test]
fn the_contacts_app_hears_once_of_every_new_mail() {
    let mut post = Post::start();
    post.arrive("old@example.com", "Before", "Hi");
    post.learn();
    let told = listening(&mut post);
    let words = "At noon.\nLena, mobile 01555 0012345\n\nOn Monday Ada wrote:\n> Shall we?";
    let boat = post.arrive("lena@example.com", "Boat", words);
    post.ask("/index", json!({}));
    let expected = ["heard lena@example.com: At noon.\nLena, mobile 01555 0012345"];
    assert_eq!(*told.borrow(), expected);

    post.deed("star", &[&boat], "inbox", "");
    post.ask("/index", json!({}));
    assert_eq!(told.borrow().len(), 1);
}

#[test]
fn the_contacts_app_hears_whom_one_wrote_to_once_it_has_left() {
    let mut post = Post::start();
    post.learn();
    let told = listening(&mut post);
    let letter = letter("k1", "2@example.org", "Boat", "At noon");
    post.ask("/send", letter);
    post.page("/");
    assert!(told.borrow().is_empty());

    post.deliver_all();
    post.page("/");
    assert!(told.borrow().is_empty());
    post.ask("/index", json!({}));
    post.ask("/index", json!({}));
    assert_eq!(*told.borrow(), ["wrote  <2@example.org>"]);
}
