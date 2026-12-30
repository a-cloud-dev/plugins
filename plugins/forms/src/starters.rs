use crate::language::pick;
use crate::paper::{Check, Choice, Head, Item, Kind, Line, Paper, Rules};

pub struct Made {
    pub head: Head,
    pub paper: Paper,
    pub rules: Rules,
}

struct Writer {
    german: bool,
    items: Vec<Item>,
}

type Said<'a> = (&'a str, &'a str);

impl Writer {
    fn say(&self, words: Said<'_>) -> String {
        pick(self.german, words.0, words.1).to_owned()
    }

    fn add(&mut self, kind: Kind, title: Said<'_>) -> &mut Item {
        let id = format!("q{}", self.items.len() + 1);
        let title = self.say(title);
        self.items.push(Item {
            id,
            kind,
            title,
            ..Item::default()
        });
        let last = self.items.len() - 1;
        &mut self.items[last]
    }

    fn needed(&mut self, kind: Kind, title: Said<'_>) -> &mut Item {
        let item = self.add(kind, title);
        item.needed = true;
        item
    }

    fn choose(&mut self, kind: Kind, title: Said<'_>, choices: &[Said<'_>]) -> &mut Item {
        let options = choices.iter().enumerate();
        let options = options
            .map(|(at, words)| Choice {
                id: format!("a{}", at + 1),
                text: self.say(*words),
                ..Choice::default()
            })
            .collect();
        let item = self.add(kind, title);
        item.options = options;
        item
    }

    fn scale(&mut self, title: Said<'_>, low: Said<'_>, high: Said<'_>) {
        let (low, high) = (self.say(low), self.say(high));
        let item = self.add(Kind::Scale, title);
        (item.low, item.high) = (1, 5);
        (item.low_words, item.high_words) = (low, high);
    }

    fn mail(&mut self) {
        let item = self.needed(Kind::Short, ("E-Mail-Adresse", "Email address"));
        item.check = Check {
            like: "mail".to_owned(),
            ..Check::default()
        };
    }
}

fn feedback(form: &mut Writer) {
    let stars = form.needed(
        Kind::Stars,
        (
            "Wie hat es dir insgesamt gefallen?",
            "How did you like it overall?",
        ),
    );
    stars.high = 5;
    let rows: [Said<'_>; 3] = [
        ("Inhalt", "Content"),
        ("Ablauf", "Organisation"),
        ("Ort", "Place"),
    ];
    let rows: Vec<Line> = rows
        .iter()
        .enumerate()
        .map(|(at, words)| Line {
            id: format!("r{}", at + 1),
            text: form.say(*words),
        })
        .collect();
    form.choose(
        Kind::Grid,
        ("Wie zufrieden warst du mit …", "How happy were you with …"),
        &[
            ("Sehr", "Very"),
            ("Eher ja", "Rather"),
            ("Eher nicht", "Not much"),
            ("Gar nicht", "Not at all"),
        ],
    )
    .rows = rows;
    form.add(Kind::Long, ("Was war gut?", "What was good?"));
    form.add(
        Kind::Long,
        ("Was sollen wir ändern?", "What should we change?"),
    );
    form.scale(
        ("Würdest du es weiterempfehlen?", "Would you recommend it?"),
        ("Auf keinen Fall", "Never"),
        ("Auf jeden Fall", "Certainly"),
    );
}

fn registration(form: &mut Writer) {
    form.needed(Kind::Short, ("Vor- und Nachname", "First and last name"));
    form.mail();
    form.add(Kind::Short, ("Telefon", "Phone"));
    let count = form.needed(
        Kind::Number,
        (
            "Mit wie vielen Personen kommst du?",
            "How many people are you bringing?",
        ),
    );
    count.check = Check {
        low: "1".to_owned(),
        high: "10".to_owned(),
        whole: true,
        ..Check::default()
    };
    form.choose(
        Kind::Many,
        ("Was esst ihr?", "What do you eat?"),
        &[
            ("Alles", "Everything"),
            ("Vegetarisch", "Vegetarian"),
            ("Vegan", "Vegan"),
        ],
    )
    .other = true;
    form.add(
        Kind::Long,
        (
            "Was sollen wir noch wissen?",
            "Anything else we should know?",
        ),
    );
}

fn order(form: &mut Writer) {
    form.needed(Kind::Short, ("Name", "Name"));
    form.mail();
    form.needed(Kind::Address, ("Lieferadresse", "Delivery address"));
    form.choose(
        Kind::Drop,
        (
            "Was möchtest du bestellen?",
            "What would you like to order?",
        ),
        &[
            ("Artikel 1", "Item 1"),
            ("Artikel 2", "Item 2"),
            ("Artikel 3", "Item 3"),
        ],
    )
    .needed = true;
    let count = form.needed(Kind::Number, ("Anzahl", "Quantity"));
    count.check = Check {
        low: "1".to_owned(),
        whole: true,
        ..Check::default()
    };
    form.add(Kind::Date, ("Wunschtermin", "Wanted by"));
    form.add(Kind::Long, ("Anmerkung", "Note"));
}

fn request(form: &mut Writer) {
    form.choose(
        Kind::One,
        ("Worum geht es?", "What is it about?"),
        &[
            ("Urlaub", "Time off"),
            ("Anschaffung", "Purchase"),
            ("Fortbildung", "Training"),
        ],
    )
    .other = true;
    form.needed(Kind::Date, ("Ab wann?", "From when?"));
    form.add(Kind::Date, ("Bis wann?", "Until when?"));
    form.add(Kind::Number, ("Kosten in Euro", "Cost in euros"));
    form.needed(Kind::Long, ("Begründung", "Reason"));
    form.add(Kind::File, ("Unterlagen", "Documents"));
}

fn quiz(form: &mut Writer) {
    let first = form.choose(
        Kind::One,
        (
            "Welcher Planet ist der Sonne am nächsten?",
            "Which planet is closest to the sun?",
        ),
        &[("Venus", "Venus"), ("Merkur", "Mercury"), ("Mars", "Mars")],
    );
    (first.points, first.right) = (1, vec!["a2".to_owned()]);
    let second = form.choose(
        Kind::Many,
        (
            "Welche dieser Zahlen sind durch 3 teilbar?",
            "Which of these numbers can be divided by 3?",
        ),
        &[("12", "12"), ("14", "14"), ("21", "21")],
    );
    (second.points, second.right) = (2, vec!["a1".to_owned(), "a3".to_owned()]);
    let right = [form.say(("Paris", "Paris"))];
    let third = form.add(
        Kind::Short,
        (
            "Wie heißt die Hauptstadt von Frankreich?",
            "What is the capital of France?",
        ),
    );
    (third.points, third.right) = (1, right.to_vec());
}

pub fn make(name: &str, german: bool) -> Made {
    let mut form = Writer {
        german,
        items: Vec::new(),
    };
    let mut rules = Rules::default();
    let title = match name {
        "feedback" => {
            feedback(&mut form);
            rules.names = false;
            ("Rückmeldung", "Feedback")
        }
        "registration" => {
            registration(&mut form);
            ("Anmeldung", "Registration")
        }
        "order" => {
            order(&mut form);
            ("Bestellung", "Order")
        }
        "request" => {
            request(&mut form);
            rules.approval = true;
            ("Antrag", "Request")
        }
        "quiz" => {
            quiz(&mut form);
            rules.quiz = true;
            ("Quiz", "Quiz")
        }
        _ => {
            form.choose(Kind::One, ("", ""), &[]);
            ("", "")
        }
    };
    Made {
        head: Head {
            title: form.say(title),
            position: 50,
            ..Head::default()
        },
        paper: Paper { items: form.items },
        rules,
    }
}
