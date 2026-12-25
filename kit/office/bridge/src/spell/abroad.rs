use std::io::Read;

use super::Speller;
use super::tests::{Tried, wrong};

const LISTS: [(&str, &[u8]); 7] = [
    (
        "danish",
        include_bytes!("../../../../../plugins/office/surface/assets/words/danish.dat"),
    ),
    (
        "dutch",
        include_bytes!("../../../../../plugins/office/surface/assets/words/dutch.dat"),
    ),
    (
        "french",
        include_bytes!("../../../../../plugins/office/surface/assets/words/french.dat"),
    ),
    (
        "polish",
        include_bytes!("../../../../../plugins/office/surface/assets/words/polish.dat"),
    ),
    (
        "portuguese",
        include_bytes!("../../../../../plugins/office/surface/assets/words/portuguese.dat"),
    ),
    (
        "brazilian",
        include_bytes!("../../../../../plugins/office/surface/assets/words/brazilian.dat"),
    ),
    (
        "spanish",
        include_bytes!("../../../../../plugins/office/surface/assets/words/spanish.dat"),
    ),
];

fn abroad() -> Result<Speller, Box<dyn std::error::Error>> {
    let mut speller = Speller::with_english();
    for (name, packed) in LISTS {
        let mut list = Vec::new();
        flate2::read::GzDecoder::new(packed).read_to_end(&mut list)?;
        speller.teach(name, &list)?;
    }
    Ok(speller)
}

#[test]
fn letters_in_other_languages_are_right() -> Tried {
    let speller = abroad()?;
    for (lang, text) in [
        (
            "fr-FR",
            "Madame, Monsieur, nous vous remercions de votre demande du 14 mars. Vous trouverez ci-joint l’offre révisée ; le délai de livraison est d'environ trois semaines. N'hésitez pas à nous contacter. Peut-être pourriez-vous nous répondre aujourd’hui ?",
        ),
        (
            "es-ES",
            "Estimados señores: Les agradecemos su solicitud del 14 de marzo. Adjuntamos la oferta revisada; el plazo de entrega es de unas tres semanas. ¿Podrían respondernos cuanto antes? Quedamos a su disposición.",
        ),
        (
            "nl-NL",
            "Geachte heer of mevrouw, hartelijk dank voor uw aanvraag van 14 maart. Bijgevoegd vindt u de herziene offerte; de levertijd bedraagt ongeveer drie weken. Wij horen graag van u. Met vriendelijke groet",
        ),
        (
            "pt-BR",
            "Prezados senhores, agradecemos a sua solicitação de 14 de março. Segue em anexo a proposta revisada; o prazo de entrega é de aproximadamente três semanas. Ficamos à disposição.",
        ),
        (
            "pt-PT",
            "Caros senhores, agradecemos o vosso pedido de 14 de março. Junto enviamos a proposta revista; o prazo de entrega é de cerca de três semanas. Com os melhores cumprimentos",
        ),
        (
            "pl-PL",
            "Szanowni Państwo, dziękujemy za zapytanie z 14 marca. W załączeniu przesyłamy poprawioną ofertę; czas dostawy wynosi około trzech tygodni. Prosimy o odpowiedź. Z poważaniem",
        ),
        (
            "da-DK",
            "Kære hr. Hansen, tak for Deres henvendelse af 14. marts. Vedlagt finder De det reviderede tilbud; leveringstiden er cirka tre uger. Vi hører gerne fra Dem. Med venlig hilsen",
        ),
    ] {
        assert_eq!(wrong(&speller, text, lang), Vec::<&str>::new(), "{lang}");
    }
    Ok(())
}

#[test]
fn slips_in_other_languages_find_their_word() -> Tried {
    let speller = abroad()?;
    for (lang, slip, meant) in [
        ("fr-CA", "developpement", "développement"),
        ("fr-FR", "l’adrese", "l’adresse"),
        ("es-MX", "exelente", "excelente"),
        ("nl-BE", "gebeurdt", "gebeurt"),
        ("pt", "excessão", "exceção"),
        ("pt-PT", "tambem", "também"),
        ("pl-PL", "ktury", "który"),
        ("da-DK", "rigtit", "rigtigt"),
    ] {
        assert_eq!(wrong(&speller, slip, lang), [slip], "{lang}");
        let found = speller.guesses(slip, lang);
        assert!(found.iter().any(|word| word == meant), "{lang}: {found:?}");
    }
    Ok(())
}
