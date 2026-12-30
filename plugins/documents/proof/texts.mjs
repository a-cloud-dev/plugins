const css = `body{margin:0;width:794px;height:1123px;box-sizing:border-box;padding:70px 75px;color:#111;background:#fff;overflow:hidden}
table{width:100%;border-collapse:collapse;margin:18px 0}td,th{padding:6px 8px;border-bottom:1px solid #888;text-align:left}td:last-child,th:last-child,td:nth-last-child(2),th:nth-last-child(2){text-align:right}
.right{text-align:right}.far{font-size:10px;margin-top:26px;border-top:1px solid #555;padding-top:8px;display:flex;justify-content:space-between}`

export const page = (font, size, body) =>
  `<!doctype html><meta charset="utf-8"><style>${css}body{font:${size}px/1.45 ${font}}</style>${body}`

const letterDe = `<p>Stadtwerke Möwenbrück GmbH<br>Hafenstraße 12, 26789 Möwenbrück</p><p>Frau<br>Käthe Süßmilch<br>Am Grünen Weg 7<br>26791 Übersee</p>
<p class="right">Möwenbrück, 14. März 2026</p><h3>Änderung Ihres Vertrages Nr. SW-2026-00417</h3>
<p>Sehr geehrte Frau Süßmilch,</p><p>vielen Dank für Ihr Vertrauen. Zum 1. Mai 2026 ändern sich die Preise für Strom und Wärme. Der Grundpreis beträgt künftig 11,90 Euro im Monat, der Arbeitspreis 31,48 Cent je Kilowattstunde. Bitte prüfen Sie die beigefügte Übersicht sorgfältig.</p>
<p>Wenn Sie nicht einverstanden sind, können Sie den Vertrag bis zum 30. April 2026 außerordentlich kündigen. Dafür genügt ein kurzes Schreiben mit Ihrer Kundennummer 8830451. Eine Begründung ist nicht nötig. Andernfalls läuft Ihr Vertrag unverändert weiter, und wir buchen den neuen Abschlag wie gewohnt von Ihrem Konto ab.</p>
<p>Für die jährliche Abrechnung benötigen wir außerdem den aktuellen Zählerstand. Sie können ihn telefonisch, schriftlich oder über unser Kundenportal übermitteln. Größere Abweichungen gegenüber dem Vorjahr erklären sich häufig durch neue Geräte oder längere Abwesenheit.</p>
<p>Bei Fragen erreichen Sie uns montags bis freitags zwischen 8 und 18 Uhr unter 04931 55501.</p><p>Mit freundlichen Grüßen</p><p>Jörg Köhler<br>Leiter Kundenservice</p>`

const letterEn = `<p>Harbour Lane Insurance Ltd<br>48 Harbour Lane, Westhaven WH3 9QT</p><p>Mr Oliver Penhaligon<br>17 Orchard Terrace<br>Westhaven WH1 4BD</p>
<p class="right">3 February 2026</p><h3>Your home insurance policy HL-774-20931</h3>
<p>Dear Mr Penhaligon,</p><p>Thank you for renewing your home insurance with us. Your new policy starts on 1 March 2026 and runs for twelve months. The yearly premium is £312.40, which includes insurance premium tax at the current rate. You can pay the whole amount at once or in ten monthly instalments.</p>
<p>Please read the enclosed schedule carefully and tell us within fourteen days if anything is wrong. In particular, check the rebuilding cost of your property and the total value of your belongings. If either figure is too low, we may not be able to settle a claim in full.</p>
<p>We have made two changes since last year. Damage caused by escaping water is now covered up to £25,000, and the excess for accidental damage has been reduced from £250 to £150. All other terms remain the same as before.</p>
<p>If you no longer need this cover, you may cancel at any time by writing to the address above. We will refund the unused part of your premium.</p><p>Yours sincerely,</p><p>Margaret Whitcombe<br>Head of Customer Care</p>`

const rows = (list) => list.map((row) => `<tr>${row.map((cell) => `<td>${cell}</td>`).join('')}</tr>`).join('')
const invoiceDe = `<h2>Rechnung</h2><p>Tischlerei Björn Öhlmann<br>Mühlgasse 3, 04567 Göhren<br>USt-IdNr. DE123450987</p><p>Bürogemeinschaft Weißdorn<br>Schloßplatz 21<br>04569 Kröbeln</p>
<p class="right">Rechnungsnummer: 2026-0193<br>Rechnungsdatum: 22.01.2026<br>Kundennummer: 10482</p>
<table><tr><th>Pos.</th><th>Bezeichnung</th><th>Menge</th><th>Einzelpreis</th><th>Betrag</th></tr>${rows([['1', 'Schreibtisch Eiche geölt', '4', '489,00 €', '1.956,00 €'], ['2', 'Bücherregal mit Rückwand', '2', '312,50 €', '625,00 €'], ['3', 'Türgriffe Messing gebürstet', '12', '18,75 €', '225,00 €'], ['4', 'Montage vor Ort, Stunden', '9', '58,00 €', '522,00 €'], ['5', 'Anfahrt und Verpackung', '1', '64,90 €', '64,90 €']])}
<tr><td></td><td>Zwischensumme</td><td></td><td></td><td>3.392,90 €</td></tr><tr><td></td><td>Umsatzsteuer 19 %</td><td></td><td></td><td>644,65 €</td></tr><tr><td></td><td><b>Gesamtbetrag</b></td><td></td><td></td><td><b>4.037,55 €</b></td></tr></table>
<p>Bitte überweisen Sie den Gesamtbetrag bis zum 05.02.2026 ohne Abzug auf das unten genannte Konto. Geben Sie dabei die Rechnungsnummer an.</p><p>Vielen Dank für Ihren Auftrag!</p>
<div class="far"><span>Sparkasse Göhren</span><span>IBAN DE02 1203 0000 0000 2020 51</span><span>Steuernummer 231/207/04567</span></div>`
const invoiceEn = `<h2>Invoice</h2><p>Bramble &amp; Finch Printing<br>Unit 6, Millbrook Yard, Ashcombe AC2 7LP<br>VAT number GB 987 6543 21</p><p>Larkspur Veterinary Practice<br>91 Church Road<br>Ashcombe AC1 3HN</p>
<p class="right">Invoice number: BF-10677<br>Invoice date: 9 April 2026<br>Order reference: LV-338</p>
<table><tr><th>Item</th><th>Description</th><th>Quantity</th><th>Unit price</th><th>Amount</th></tr>${rows([['A41', 'Appointment cards, recycled', '2,000', '£0.06', '£120.00'], ['B07', 'Letterhead, 120 gsm', '1,500', '£0.09', '£135.00'], ['C22', 'Window stickers, weatherproof', '40', '£2.35', '£94.00'], ['D13', 'Folded leaflets, six pages', '800', '£0.31', '£248.00'], ['E90', 'Delivery by courier', '1', '£14.50', '£14.50']])}
<tr><td></td><td>Subtotal</td><td></td><td></td><td>£611.50</td></tr><tr><td></td><td>VAT 20%</td><td></td><td></td><td>£122.30</td></tr><tr><td></td><td><b>Total due</b></td><td></td><td></td><td><b>£733.80</b></td></tr></table>
<p>Payment is due within 30 days. Please quote the invoice number with your bank transfer.</p>
<div class="far"><span>Ashcombe Building Society</span><span>Sort code 20-45-77</span><span>Account number 31926819</span></div>`

const smallDe = `<h3>Allgemeine Geschäftsbedingungen</h3>${['§ 1 Geltungsbereich. Für alle Lieferungen und Leistungen gelten ausschließlich die nachfolgenden Bedingungen in der zum Zeitpunkt der Bestellung gültigen Fassung. Abweichende Bedingungen des Käufers werden nicht anerkannt, es sei denn, der Verkäufer stimmt ihrer Geltung ausdrücklich schriftlich zu.', '§ 2 Rücktritt. Der Käufer kann binnen vierzehn Tagen ohne Angabe von Gründen zurücktreten. Die Frist beginnt mit dem Tag, an dem die Ware übergeben wurde. Zur Wahrung der Frist genügt die rechtzeitige Absendung der Erklärung.', '§ 3 Gewährleistung. Mängel sind unverzüglich nach Entdeckung anzuzeigen. Bei berechtigten Beanstandungen erfolgt nach Wahl des Käufers Nachbesserung oder Ersatzlieferung. Schlägt die Nacherfüllung fehl, kann der Käufer den Kaufpreis mindern.', '§ 4 Haftung. Der Verkäufer haftet unbeschränkt für Vorsatz und grobe Fahrlässigkeit. Für leichte Fahrlässigkeit haftet er nur bei Verletzung wesentlicher Vertragspflichten, begrenzt auf den vorhersehbaren Schaden.', '§ 5 Eigentumsvorbehalt. Die Ware bleibt bis zur vollständigen Bezahlung Eigentum des Verkäufers. Verpfändungen oder Sicherungsübereignungen sind während dieser Zeit unzulässig.', '§ 6 Datenschutz. Persönliche Angaben werden nur gespeichert, soweit dies für die Durchführung des Vertrages nötig ist, und nach Ablauf der gesetzlichen Fristen gelöscht.'].map((text) => `<p>${text}</p>`).join('')}`

export const TEXTS = {
  'letter-de': page('Carlito', 15.5, letterDe),
  'letter-en': page('"Liberation Serif",Caladea,serif', 16, letterEn),
  'invoice-de': page('"Liberation Sans",Arial,sans-serif', 13.5, invoiceDe),
  'invoice-en': page('Inter,sans-serif', 13, invoiceEn),
  'small-de': page('"Liberation Sans",sans-serif', 9.3, smallDe),
}
