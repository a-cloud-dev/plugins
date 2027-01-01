use super::kit::Post;

const CAMPAIGNS: [[&str; 9]; 3] = [
    [
        "cheap", "watches", "discount", "today", "luxury", "replica", "order", "shipping", "offer",
    ],
    [
        "account",
        "suspended",
        "verify",
        "password",
        "urgent",
        "security",
        "payment",
        "confirm",
        "immediately",
    ],
    [
        "winner", "lottery", "prize", "claim", "million", "transfer", "selected", "lucky", "reward",
    ],
];
const FILLERS: [&str; 6] = ["friend", "monday", "gentle", "number", "notice", "summer"];
const EARLIER: [&str; 10] = [
    "Summer camp for the children",
    "Order of the talks on Monday",
    "Payment for the summer camp",
    "Your order from the bakery",
    "Account of the last meeting",
    "Security at the harbour",
    "Offer from the sailmaker",
    "Confirm your seat for dinner",
    "Number of guests on Monday",
    "Notice of the general meeting",
];
const GOOD: [&str; 20] = [
    "Minutes of the board meeting",
    "Your order has been shipped",
    "Invoice for the boat repair",
    "Confirm the payment for the summer camp",
    "Discount for members of the rowing club",
    "Payment received, thank you",
    "Security training on Monday",
    "New password rules for the office",
    "Dinner on Friday",
    "Photos of the harbour tour",
    "Transfer of the domain example.org",
    "Shipping times over the holidays",
    "Winner of the regatta",
    "Account of our journey through Norway",
    "Selected papers for the seminar",
    "Offer for the new sails",
    "Question about the timetable",
    "Your account statement for May",
    "Urgent: the water is off today",
    "Please confirm your account for the seminar",
];

fn spam(campaign: usize, number: usize) -> String {
    let words = CAMPAIGNS[campaign];
    let step = [1, 2, 4][number % 3];
    let mut subject: Vec<&str> = (0..4).map(|at| words[(number + at * step) % 9]).collect();
    subject.push(FILLERS[number % 6]);
    subject.join(" ")
}

fn effect(marks: usize) -> (usize, usize) {
    let mut post = Post::start();
    for (at, subject) in EARLIER.iter().enumerate() {
        let id = post.arrive(&format!("e{at}@example.com"), subject, "Hello");
        post.deed("read", &[&id], "inbox", "");
    }
    for number in 0..marks {
        for campaign in 0..3 {
            let from = format!("s{campaign}n{number}@example.net");
            let id = post.arrive(&from, &spam(campaign, number), "Look");
            post.deed("spam", &[&id], "inbox", "");
        }
    }
    for number in 20..30 {
        for campaign in 0..3 {
            let from = format!("s{campaign}n{number}@example.net");
            post.arrive(&from, &spam(campaign, number), "Look");
        }
    }
    post.learn();
    let missed = post.subjects("/").len() - EARLIER.len();
    for (at, subject) in GOOD.iter().enumerate() {
        post.arrive(&format!("p{at}@example.com"), subject, "Hello");
    }
    post.learn();
    let shown = post.subjects("/");
    let hidden = GOOD
        .iter()
        .filter(|one| !shown.iter().any(|two| two == *one));
    let (caught, hidden) = (30 - missed, hidden.count());
    (caught, hidden)
}

#[test]
fn what_a_person_marks_is_recognised_from_new_senders_and_good_mail_stays() {
    let found = [0, 3, 6, 12].map(effect);
    println!("caught of 30, hidden of 20: {found:?}");
    let [untaught, .., taught] = found;
    assert_eq!(untaught, (0, 0));
    assert!(taught.0 >= 27, "{found:?}");
    assert!(found.iter().all(|(_, hidden)| *hidden == 0), "{found:?}");
}
