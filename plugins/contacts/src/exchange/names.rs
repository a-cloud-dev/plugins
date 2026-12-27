use super::columns::{AddressPart, List, Part};

pub const SINGLE: &[(Part, &[&str])] = &[
    (
        Part::Name,
        &[
            "name",
            "full name",
            "display name",
            "vollständiger name",
            "anzeigename",
            "contact",
        ],
    ),
    (
        Part::Prefix,
        &["name prefix", "title", "prefix", "anrede", "titel"],
    ),
    (
        Part::Given,
        &["first name", "given name", "vorname", "firstname"],
    ),
    (
        Part::Middle,
        &[
            "middle name",
            "additional name",
            "weitere vornamen",
            "zweiter vorname",
        ],
    ),
    (
        Part::Family,
        &[
            "last name",
            "family name",
            "surname",
            "nachname",
            "lastname",
            "familienname",
        ],
    ),
    (Part::Suffix, &["name suffix", "suffix"]),
    (
        Part::PhoneticGiven,
        &["phonetic first name", "given name yomi", "given yomi"],
    ),
    (
        Part::PhoneticFamily,
        &["phonetic last name", "family name yomi", "surname yomi"],
    ),
    (Part::Nickname, &["nickname", "spitzname"]),
    (Part::FileAs, &["file as", "speichern unter"]),
    (
        Part::Company,
        &[
            "organization name",
            "organization 1 - name",
            "company",
            "company name",
            "organization",
            "firma",
            "unternehmen",
            "organisation",
        ],
    ),
    (
        Part::Department,
        &[
            "organization department",
            "organization 1 - department",
            "department",
            "abteilung",
        ],
    ),
    (
        Part::Job,
        &[
            "organization title",
            "organization 1 - title",
            "job title",
            "position",
            "role",
            "berufsbezeichnung",
        ],
    ),
    (
        Part::Birthday,
        &["birthday", "geburtstag", "date of birth", "geburtsdatum"],
    ),
    (
        Part::Notes,
        &["notes", "note", "notizen", "notiz", "comment", "comments"],
    ),
    (
        Part::Labels,
        &[
            "labels",
            "group membership",
            "categories",
            "groups",
            "kategorien",
            "gruppen",
            "tags",
        ],
    ),
];

pub const LISTS: &[(List, &str, &[&str])] = &[
    (
        List::Email,
        "other",
        &[
            "e-mail address",
            "e-mail 2 address",
            "e-mail 3 address",
            "email",
            "e-mail",
            "email address",
            "mail",
            "e-mail-adresse",
            "e-mail 2: adresse",
            "e-mail 3: adresse",
            "primary email",
            "secondary email",
            "primäre e-mail-adresse",
            "sekundäre e-mail-adresse",
        ],
    ),
    (
        List::Email,
        "work",
        &["work email", "business email", "e-mail geschäftlich"],
    ),
    (
        List::Email,
        "home",
        &["home email", "personal email", "e-mail privat"],
    ),
    (
        List::Phone,
        "mobile",
        &[
            "mobile phone",
            "mobile",
            "cell",
            "cell phone",
            "mobile number",
            "mobiltelefon",
            "handy",
            "mobil",
        ],
    ),
    (
        List::Phone,
        "home",
        &[
            "home phone",
            "home phone 2",
            "telefon (privat)",
            "telefon privat",
            "telefon (privat 2)",
        ],
    ),
    (
        List::Phone,
        "work",
        &[
            "business phone",
            "business phone 2",
            "company main phone",
            "work phone",
            "telefon geschäftlich",
            "telefon geschäftlich 2",
            "telefon firma",
        ],
    ),
    (
        List::Phone,
        "fax",
        &[
            "business fax",
            "home fax",
            "fax number",
            "other fax",
            "fax",
            "fax geschäftlich",
            "fax privat",
        ],
    ),
    (
        List::Phone,
        "other",
        &[
            "other phone",
            "primary phone",
            "phone",
            "phone number",
            "telephone",
            "telefon",
            "telefonnummer",
            "weiteres telefon",
            "car phone",
            "radio phone",
            "pager",
            "pager number",
        ],
    ),
    (
        List::Site,
        "other",
        &[
            "web page",
            "website",
            "personal web page",
            "web page 1",
            "web page 2",
            "url",
            "webseite",
            "homepage",
        ],
    ),
    (List::Date, "anniversary", &["anniversary", "jahrestag"]),
    (
        List::Relation,
        "spouse",
        &["spouse", "partner", "ehepartner", "partner/in"],
    ),
    (List::Relation, "child", &["children", "kinder"]),
    (
        List::Relation,
        "manager",
        &["manager's name", "manager", "vorgesetzte(r)"],
    ),
    (
        List::Relation,
        "assistant",
        &["assistant's name", "assistant", "name assistent"],
    ),
];

pub const BORN: [&[&str]; 3] = [
    &["birth year", "geburtsjahr"],
    &["birth month", "geburtsmonat"],
    &["birth day", "geburtstag (tag)"],
];

pub const IGNORED: &[&str] = &[
    "account",
    "billing information",
    "directory server",
    "e-mail type",
    "e-mail 2 type",
    "e-mail 3 type",
    "e-mail display name",
    "e-mail 2 display name",
    "e-mail 3 display name",
    "gender",
    "government id number",
    "initials",
    "internet free busy",
    "keywords",
    "language",
    "mileage",
    "photo",
    "priority",
    "private",
    "sensitivity",
    "user 1",
    "user 2",
    "user 3",
    "user 4",
    "yomi name",
    "phonetic middle name",
    "additional name yomi",
    "short name",
    "maiden name",
    "subject",
    "geschlecht",
    "priorität",
    "vertraulichkeit",
];

pub const NUMBERED: &[(&str, List)] = &[
    ("e-mail", List::Email),
    ("phone", List::Phone),
    ("website", List::Site),
    ("im", List::Chat),
    ("event", List::Date),
    ("relation", List::Relation),
    ("custom field", List::Custom),
];

pub const PLACES: &[(AddressPart, &[&str])] = &[
    (
        AddressPart::Street,
        &["street", "address", "straße", "adresse"],
    ),
    (
        AddressPart::Extended,
        &[
            "extended address",
            "street 2",
            "address 2",
            "po box",
            "address po box",
            "postfach",
        ],
    ),
    (AddressPart::City, &["city", "town", "ort", "stadt"]),
    (
        AddressPart::Region,
        &["state", "region", "state/province", "bundesland"],
    ),
    (
        AddressPart::Code,
        &[
            "postal code",
            "zip",
            "zip code",
            "zipcode",
            "postleitzahl",
            "plz",
        ],
    ),
    (
        AddressPart::Country,
        &["country/region", "country", "land/region", "land"],
    ),
];

pub const OWNERS: &[(&str, &str)] = &[
    ("business", "work"),
    ("work", "work"),
    ("home", "home"),
    ("other", "other"),
];

pub const OWNERS_AFTER: &[(&str, &str)] = &[
    ("geschäftlich", "work"),
    ("privat", "home"),
    ("weitere", "other"),
];
