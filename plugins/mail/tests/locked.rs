use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::serde_json::Value;
use mail::smtp::Reach;
use mail::{inherited, mailbox, notices, office, prefs};

use super::handing::{HERS, count, goes, left_to_ben, mailboxes, to};
use super::kit::Post;
use super::leftovers::filled;

#[test]
fn a_team_folder_locks_the_mail_and_refuses_what_comes() {
    let mut post = Post::start();
    filled(&mut post);
    goes(&mut post, "1", GivenTo::TeamFolder("9".to_owned()));

    let resting = "SELECT count(*) FROM inherited WHERE owner = '1' AND person = ''
        AND address = '1@example.org'";
    assert_eq!(count(&mut post, resting), 1);
    for (table, left) in [
        ("SELECT count(*) FROM letter WHERE person = '1'", 1),
        ("SELECT count(*) FROM address WHERE person = '1'", 1),
        ("SELECT count(*) FROM filter", 0),
        ("SELECT count(*) FROM writing", 0),
    ] {
        assert_eq!(count(&mut post, table), left, "{table}");
    }
    assert_eq!(post.app.stand_ins().search.len(), 0);
    post.ben();
    assert_eq!(mailboxes(&mut post), [Value::Null; 0]);
    assert_eq!(post.get(HERS), Answer::NotFound);
    for address in ["1@example.org", "1+news@example.org"] {
        let reach = post.app.run(|| office::reach(address)).unwrap();
        assert!(reach == Reach::Unknown, "{address}");
    }
    post.app.deliver(PERSON_REMOVED, "1").unwrap();
    assert_eq!(count(&mut post, resting), 1);
}

#[test]
fn mail_that_was_handed_over_is_locked_too_when_the_heir_leaves_for_a_team_folder() {
    let mut post = left_to_ben();
    goes(&mut post, "2", GivenTo::TeamFolder("9".to_owned()));
    let resting = "SELECT count(*) FROM inherited WHERE person = ''";
    assert_eq!(count(&mut post, resting), 2);
    assert_eq!(
        count(&mut post, "SELECT count(*) FROM letter WHERE person = '1'"),
        1
    );
}

#[test]
fn the_mail_is_locked_when_the_chosen_person_is_gone_too() {
    let mut post = Post::start();
    filled(&mut post);
    post.app.stand_ins().remove_person("2", GivenTo::Nobody);
    goes(&mut post, "1", to("2"));
    let resting = "SELECT count(*) FROM inherited WHERE owner = '1' AND person = ''";
    assert_eq!(count(&mut post, resting), 1);
    let kept = "SELECT count(*) FROM letter WHERE person = '1' AND subject = 'Boat'";
    assert_eq!(count(&mut post, kept), 1);
}

fn locked() -> Post {
    let mut post = Post::start();
    filled(&mut post);
    goes(&mut post, "1", GivenTo::TeamFolder("9".to_owned()));
    post
}

#[test]
fn trash_and_spam_of_a_locked_mailbox_wait_for_whoever_gets_it() {
    let mut post = Post::start();
    for subject in ["Boat", "Oars"] {
        post.arrive("lena@example.com", subject, "At noon");
    }
    post.page("/");
    let old = "UPDATE slot SET since = now() - interval '40 days', folder = (
        SELECT f.id FROM shelf f JOIN letter l ON l.person = f.person
        WHERE l.id = slot.letter AND f.kind = CASE l.subject WHEN 'Boat' THEN 'trash' ELSE 'spam' END)";
    post.app.run(|| statement(old).execute()).unwrap();
    goes(&mut post, "1", GivenTo::TeamFolder("9".to_owned()));

    post.app.run_job("sweep", "null").unwrap();
    let kept = "SELECT count(*) FROM letter WHERE person = '1'";
    assert_eq!(count(&mut post, kept), 2);

    let handed = "UPDATE inherited SET person = '2'";
    post.app.run(|| statement(handed).execute()).unwrap();
    post.app.run_job("sweep", "null").unwrap();
    assert_eq!(count(&mut post, kept), 0);
}

#[test]
fn nobody_is_told_of_mail_in_a_locked_mailbox() {
    let mut post = locked();
    let told = post.app.stand_ins().notifications.len();
    let tell = || {
        mailbox::on_behalf_of("1", || {
            let found = statement("SELECT id FROM letter LIMIT 1").one::<(i64,)>()?;
            let head = mailbox::lines(&[found.unwrap_or_default().0.to_string()])?;
            notices::tell("arrived", &prefs::load("1")?, &head[0])
        })
    };
    post.app.run(tell).unwrap();
    assert_eq!(post.app.stand_ins().notifications.len(), told);
}

#[test]
fn a_caller_without_an_id_owns_no_locked_mailbox() {
    let mut post = locked();
    post.app.sign_in("", "");
    assert!(post.app.run(|| inherited::all("")).unwrap().is_empty());
    assert_eq!(post.get(HERS), Answer::NotFound);
    post.delete("/inherited/1");
    assert_eq!(count(&mut post, "SELECT count(*) FROM inherited"), 1);
}
