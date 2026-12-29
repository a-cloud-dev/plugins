import { page } from './texts.mjs'

const taxDe = `<p>Finanzamt Grünfurt<br>Schloßplatz 4<br>99871 Grünfurt</p><p class="right">Steuernummer 151/234/50987<br>Grünfurt, 07.08.2025</p>
<p>Herrn und Frau<br>Björn und Ayşe Großkreutz<br>Mühlgasse 19a<br>99873 Bad Wörlau</p><h3>Bescheid für 2024 über Einkommensteuer</h3>
<p>Der Bescheid ergeht nach § 165 Abs. 1 Satz 2 AO teilweise vorläufig.</p>
<table><tr><th>Festsetzung</th><th>Einkommensteuer</th><th>Solidaritätszuschlag</th></tr><tr><td>Festgesetzt werden</td><td>8.412,00</td><td>0,00</td></tr><tr><td>Abzug vom Lohn</td><td>9.107,53</td><td>0,00</td></tr><tr><td>Bereits getilgt</td><td>120,00</td><td>0,00</td></tr><tr><td>Erstattung</td><td>815,53</td><td>0,00</td></tr></table>
<p>Das Guthaben wird auf das Konto mit den Endziffern 4471 überwiesen. Gegen diesen Bescheid können Sie innerhalb eines Monats nach Bekanntgabe Einspruch einlegen. Der Einspruch ist schriftlich einzureichen oder zur Niederschrift zu erklären.</p><p>Dieser Bescheid ist maschinell erstellt und ohne Unterschrift gültig.</p>`

const phoneDe = `<div style="background:#1f4e79;color:#fff;padding:14px 16px;font-size:20px"><b>Funkwelle Telekommunikation</b></div>
<p>Rechnungsnummer: FW-88120447<br>Kundennummer: 4400981<br>Rechnungsdatum: 02.11.2025<br>Fällig am: 16.11.2025</p><h3>Ihre Rechnung für Oktober 2025</h3>
<table border="1" style="border:1px solid #333"><tr><th>Leistung</th><th>Zeitraum</th><th>Netto</th><th>Brutto</th></tr><tr><td>Tarif Zuhause Plus</td><td>01.10. bis 31.10.</td><td>25,17 €</td><td>29,95 €</td></tr><tr><td>Festnetz ins Ausland</td><td>12 Minuten</td><td>1,43 €</td><td>1,70 €</td></tr><tr><td>Miete für den Router</td><td>01.10. bis 31.10.</td><td>4,20 €</td><td>5,00 €</td></tr><tr><td>Gutschrift Störung</td><td>14.10.2025</td><td>-2,52 €</td><td>-3,00 €</td></tr></table>
<p class="right"><b>Rechnungsbetrag 33,65 €</b></p><p>Den Betrag buchen wir frühestens am 16.11.2025 von Ihrem Konto ab. Einwendungen können Sie binnen acht Wochen nach Zugang der Rechnung erheben.</p>
<div class="far"><span>Funkwelle Telekommunikation GmbH<br>Sendemastweg 3<br>70599 Höhenfeld</span><span>Geschäftsführung<br>Dr. Meike Aßmann<br>Lüder Öztürk</span><span>Amtsgericht Höhenfeld<br>HRB 20931<br>Telefon 0711 55573</span></div>`

const clauses = ['Vermietet wird die Wohnung im zweiten Obergeschoss links, bestehend aus drei Zimmern, Küche, Diele, Bad und Balkon.', 'Das Mietverhältnis beginnt am 1. September 2025 und läuft auf unbestimmte Zeit.', 'Die monatliche Grundmiete beträgt 890,00 Euro. Hinzu kommt eine Vorauszahlung auf die Betriebskosten von 215,00 Euro.', 'Die Miete ist spätestens am dritten Werktag eines Monats im Voraus zu zahlen.', 'Die Kaution beträgt 2.670,00 Euro und darf in drei gleichen Raten geleistet werden.', 'Kleine Reparaturen trägt der Mieter bis zu 100 Euro im Einzelfall und höchstens 300 Euro im Jahr.', 'Haustiere dürfen nur mit Zustimmung gehalten werden, ausgenommen sind Kleintiere wie Zierfische und Hamster.', 'Bei Auszug ist die Wohnung besenrein und mit sämtlichen Schlüsseln zurückzugeben.']
const rentDe = `<h2 style="text-align:center">Mietvertrag über Wohnraum</h2><p>zwischen Wohnbau Ährental eG, Brückenstraße 88, 34560 Ährental und Frau Zoë Quandt-Jäger, geboren am 23.06.1991</p>
<div style="column-count:2;column-gap:34px;text-align:justify">${clauses.map((text, at) => `<p><b>§ ${at + 1}</b> ${text}</p>`).join('')}</div>
<p style="margin-top:60px">Ährental, den 18. Juli 2025</p>`

const schoolEn = `<h2>Millbrook Primary School</h2><p><i>Bridge Road, Millbrook, telephone 01632 960447</i></p><p>12 September 2025</p><p>Dear parents and carers,</p>
<p>Our autumn visit to the Museum of Rivers takes place on Thursday 9 October. The coach leaves at 8.45 am and returns by 3.30 pm. Each child needs a packed lunch, a waterproof coat and sensible shoes.</p>
<ul><li>Cost per child: £14.50</li><li>Reply by: 26 September 2025</li><li>Payment reference: MUS-Y5-2025</li></ul>
<p>If the cost is difficult for your family, please speak to Mrs Adeyemi in the school office. Everything you tell her stays private. We also need six volunteers to walk with small groups; let your class teacher know if you can join us.</p><p>Yours sincerely,</p><p>Gwendolyn Fairweather<br>Head teacher</p>`

export const TEXTS = {
  'tax-de': page('"Liberation Mono",monospace', 13, taxDe),
  'phone-de': page('"DejaVu Sans",sans-serif', 12.5, phoneDe),
  'rent-de': page('"DejaVu Serif",serif', 12, rentDe),
  'school-en': page('Caladea,serif', 17, schoolEn),
}
