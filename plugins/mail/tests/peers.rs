use std::cell::RefCell;
use std::rc::Rc;

use acloud::prelude::*;
use acloud::serde_json::json;
use mail::contacts::Person;

use crate::kit::Post;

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
