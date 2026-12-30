use super::{Class, Facts, Leaf, of};

const TODAY: &str = "2026-12-29";

type Told = (
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<Class>,
);

fn read(text: &str) -> Facts {
    of(&[Leaf { text, sure: None }], TODAY)
}

fn told(text: &str) -> Told {
    let facts = read(text);
    let number = facts.number;
    (facts.date, facts.amount, number, facts.sender, facts.kind)
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[test]
fn a_german_invoice_tells_who_when_how_much_and_its_number() {
    let text = "Tischlerei Öhlmann\nAm Mühlbach 7, 30024 Grünau\nFrau Käthe Süßmilch\nDeichweg 3\n24999 Möwenbucht\nRechnungsnummer: RE-2025-00417\nRechnungsdatum: 18.08.2025\nFällig am: 01.09.2025\nRechnung\nNr.\tLeistung\tDatum\tMenge\tPreis\tSumme\n1\tAnfahrt\t02.08.2025\t2\t50,00\t100,00\nNetto 1.100,00 EUR\nUmsatzsteuer 19 % 209,00 EUR\nGesamtbetrag 1.309,00 EUR";
    let wanted = (
        some("2025-08-18"),
        Some(130_900),
        some("RE-2025-00417"),
        some("Tischlerei Öhlmann"),
        Some(Class::Invoice),
    );
    assert_eq!(told(text), wanted);
    assert_eq!(read(text).currency, some("EUR"));
}

#[test]
fn letters_in_other_languages_and_forms_are_understood() {
    let english = "Ashcombe Water Ltd\n4 Mill Lane\nMr Tom Hale\nInvoice No. AW/20931\nInvoice date: September 12, 2025\nPayment due 26 September 2025\nSubtotal £1,000.00\nVAT £200.00\nTotal due £1,200.00\nKind regards";
    let wanted = (
        some("2025-09-12"),
        Some(120_000),
        some("AW/20931"),
        some("Ashcombe Water Ltd"),
        Some(Class::Invoice),
    );
    assert_eq!(told(english), wanted);
    let french = "Menuiserie Lefèvre SARL\nFacture n° 2025-118\nLyon, le 3 août 2025\nTotal HT 1 000,00 €\nTVA 20 % 200,00 €\nTotal TTC à payer 1 200,00 €";
    let facts = read(french);
    assert_eq!(
        (facts.date, facts.amount, facts.kind),
        (some("2025-08-03"), Some(120_000), Some(Class::Invoice))
    );
    assert_eq!(facts.number, some("2025-118"));
}

#[test]
fn a_reminder_about_an_invoice_is_a_reminder() {
    let text = "Finanzamt Lindenau\n\nFrau Käthe Süßmilch\nDatum: 18.08.2025\nMahnung Nr. DK0453813\nSehr geehrte Damen und Herren,\ndie Rechnung vom 01.07.2025 ist offen.\nOffener Betrag 45,10 EUR\nMit freundlichen Grüßen\nFinanzamt Lindenau";
    let wanted = (
        some("2025-08-18"),
        Some(4_510),
        some("DK0453813"),
        some("Finanzamt Lindenau"),
        Some(Class::Reminder),
    );
    assert_eq!(told(text), wanted);
}

#[test]
fn what_is_not_there_is_not_made_up() {
    let text = "Hallo Oma,\nuns geht es gut. Das Wetter ist schön, 12 Grad.\nBis bald";
    let letter = Facts {
        kind: Some(Class::Letter),
        ..Facts::default()
    };
    assert_eq!(read(text), letter);
    assert_eq!(read(""), Facts::default());
    let days = "Rechnung\nFällig am 31.02.2025, 99.99.2025, 1.2.3.4";
    assert_eq!(read(days).date, None);
}

#[test]
fn a_value_that_was_hard_to_read_is_doubted() {
    let text = "Datum: 18.08.2025\nGesamtbetrag 45,10 EUR";
    let sure = [(17, 97), (60, 70)];
    let leaf = Leaf {
        text,
        sure: Some(&sure),
    };
    assert_eq!(of(&[leaf], TODAY).doubted, ["amount"]);
}

#[test]
fn the_day_of_the_letter_is_told_from_the_days_in_it() {
    let day = |text: &str| read(text).date;
    let german = "Bescheid\ngeb. 02.12.1979\nIhr Antrag vom 02.06.2025\nTannenrode, 15.07.2025\nab dem 01.08.2025";
    assert_eq!(day(german), some("2025-07-15"));
    let american = "Invoice\nInvoice Date\t02/03/2025\nDue Date\t02/26/2025\nTotal $12.00";
    assert_eq!(day(american), some("2025-02-03"));
    let british = "Invoice\nInvoice Date\t02/03/2025\nDue Date\t26/03/2025\nTotal £12.00";
    assert_eq!(day(british), some("2025-03-02"));
    let visit = "Eye Clinic\nDate typed: 12/05/2025\nDate: Tuesday 24 June 2025";
    assert_eq!(day(visit), some("2025-05-12"));
}

#[test]
fn a_number_may_stand_in_groups_or_under_its_name() {
    let number = |text: &str| read(text).number;
    let under = "Herrn Konstantin Wrede\tVersicherungsschein-Nr.\nMühlenberg 33\tHR 60-118.442-7";
    assert_eq!(number(under), some("HR 60-118.442-7"));
    let groups = "Attestation\nN° de contrat : MH 5520 118 04\nTel. 0342 77 19 05";
    assert_eq!(number(groups), some("MH 5520 118 04"));
    let customer = "Kundennummer 10442\nRechnung RG 24/3390 vom 09.12.2024";
    assert_eq!(number(customer), some("RG 24/3390"));
    assert_eq!(
        number("Telefon 0800 000 7 333\nSteuer-ID 61 774 208 593"),
        None
    );
}

#[test]
fn sums_in_passing_are_no_amount_of_the_letter() {
    let amount = |text: &str| read(text).amount;
    let news = "Guten Tag Herr Wrede,\nbei einem Einkommen von 3.000 Euro erhöht sich Ihr Anteil um 7,50 Euro.";
    assert_eq!(amount(news), None);
    let credit = "Bescheid\nFestgesetzt werden\t6.214,00\nDas Guthaben von 418,73 € wird erstattet";
    assert_eq!(amount(credit), Some(41_873));
    let receipt = "Quittung\nGesamt EUR  450,--";
    assert_eq!(amount(receipt), Some(45_000));
    let torn = "Rechnung\nGesamtbetrag 2293, 72 EUR";
    assert_eq!(amount(torn), Some(229_372));
}

#[test]
fn labels_and_sums_torn_apart_find_each_other() {
    let torn = "Rechnung\nTelefon\nSumme netto\nUmsatzsteuer\nZu zahlender Betrag\n\nEUR\n40,00\n40,00\n7,60\n47,60\n";
    assert_eq!(read(torn).amount, Some(4_760));
    let under = "Invoice\nTotal charges\n$553.00\nYOUR RESPONSIBILITY\n$75.32\n";
    assert_eq!(read(under).amount, Some(7_532));
}

#[test]
fn what_is_left_to_pay_wins_over_the_whole() {
    let advance =
        "FACTURE\nTotal TTC\t1 368,60 €\nAcompte versé\t-400,00 €\nNET À PAYER\t968,60 €\n";
    assert_eq!(read(advance).amount, Some(96_860));
    let settled = "Betriebskostenabrechnung\nSumme\t1.705,55\nIhre Vorauszahlungen\t1.860,00\nErgebnis zu Ihren Gunsten\t154,45\n";
    assert_eq!(read(settled).amount, Some(15_445));
    let nameless = "Fatura\nKalem\t100,00 TL\nDiğer\t50,00 TL\nXyz\t150,00 TL\n";
    assert_eq!(read(nameless).amount, Some(15_000));
}

#[test]
fn a_sum_in_brackets_a_rate_and_a_change_are_not_the_amount() {
    let aside = "Beitragsrechnung\nJahresbeitrag mit Versicherungsteuer (66,82 €)\n418,53 €\n";
    assert_eq!(read(aside).amount, Some(41_853));
    let rate = "Gentili genitori,\nda versare sono € 4,80 a pasto.\nCordiali saluti\n";
    assert_eq!(read(rate).amount, None);
    let change = "Liebe Mitglieder,\nJahresbeitrag steigt von 48 € auf 55 €\nViele Grüße\n";
    assert_eq!(read(change).amount, None);
}
