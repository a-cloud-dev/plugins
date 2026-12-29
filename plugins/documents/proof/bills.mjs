import { page } from './texts.mjs'

const dice = (seed) => () => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return seed / 4294967296
}
const FONTS = ['"Liberation Sans",sans-serif', 'Carlito,sans-serif', '"DejaVu Sans",sans-serif', '"Liberation Serif",serif', '"Liberation Mono",monospace', 'Inter,sans-serif']
const FRAMES = [
  'td,th{border:1px solid #333}',
  'td,th{border:1px solid #999}',
  'td,th{border:2px solid #000} th{background:#ddd}',
  'td,th{border:1px solid #666} tr:nth-child(even) td{background:#eee}',
  'td,th{border:1px solid #333} th{background:#234;color:#fff}',
  'table{border:1px solid #333} td,th{border-left:1px solid #333} th{border-bottom:2px solid #333}',
]
const WORK = ['Beratung vor Ort', 'Ölwechsel mit Filter', 'Fußleisten weiß', 'Wartung der Heizung', 'Schlüssel nachmachen', 'Anfahrt pauschal', 'Kleinteile', 'Entsorgung Altöl', 'Gerüst für eine Woche', 'Türblatt Buche', 'Übergabe und Prüfung', 'Miete Hebebühne']
const FIRMS = ['Tischlerei Öhlmann', 'Kfz-Betrieb Straßer', 'Sanitär Weißgerber GmbH', 'Malerei Brückner', 'Gartenbau Süßkind', 'Elektro Jäger & Söhne']

const two = (value) => String(value).padStart(2, '0')
const money = (cents) => (cents / 100).toFixed(2).replace('.', ',').replace(/\B(?=(\d{3})+(?!\d))/g, '.')

function bill(seed) {
  const roll = dice(seed * 7919 + 13)
  const some = (most) => Math.floor(roll() * most)
  const one = (list) => list[some(list.length)]
  const digits = (many) => Array.from({ length: many }, () => some(10)).join('')
  const day = () => `${two(1 + some(28))}.${two(1 + some(12))}.${2019 + some(8)}`
  const number = one([() => `RE-${2019 + some(8)}-${digits(5)}`, () => `${digits(8)}`, () => `R${digits(3)}/${digits(4)}`, () => `${digits(2)}-${digits(4)}-KD${digits(3)}`])()
  const iban = `DE${digits(2)} ${digits(4)} ${digits(4)} ${digits(4)} ${digits(4)} ${digits(2)}`
  const rows = Array.from({ length: 4 + some(6) }, (_, at) => ({ at: at + 1, name: one(WORK), day: day(), many: 1 + some(12), price: 100 + some(90000) }))
  const net = rows.reduce((sum, row) => sum + row.many * row.price, 0)
  const tax = Math.round(net * 0.19)
  const firm = one(FIRMS)
  const table = rows.map((row) => `<tr><td>${row.at}</td><td>${row.name}</td><td>${row.day}</td><td style="text-align:right">${row.many}</td><td style="text-align:right">${money(row.price)}</td><td style="text-align:right">${money(row.price * row.many)}</td></tr>`).join('')
  const html = `<style>table{border-collapse:collapse;width:100%} td,th{padding:${3 + some(5)}px 7px} ${FRAMES[seed % FRAMES.length]}</style>
<p><b>${firm}</b><br>Am Mühlbach ${1 + some(90)}, ${10000 + some(89999)} Grünau</p>
<p class="right">Rechnungsnummer: ${number}<br>Rechnungsdatum: ${day()}<br>Fällig am: ${day()}</p><h3>Rechnung</h3>
<table><tr><th>Nr.</th><th>Leistung</th><th>Datum</th><th>Menge</th><th>Preis</th><th>Summe</th></tr>${table}</table>
<p class="right">Netto ${money(net)} EUR<br>Umsatzsteuer 19 % ${money(tax)} EUR<br><b>Gesamtbetrag ${money(net + tax)} EUR</b></p>
<p>Bitte überweisen Sie den Betrag auf das Konto ${iban}. Vielen Dank für Ihren Auftrag.</p>`
  return { html: page(FONTS[some(FONTS.length)], 12 + some(4), html), number }
}

const named = (start) => Array.from({ length: 12 }, (_, at) => [`${start}${two(at)}`, bill((start === 'kept' ? 500 : 0) + at)])
const ALL = [...named('tuned'), ...named('kept')]

export const TEXTS = Object.fromEntries(ALL.map(([name, { html }]) => [name, html]))
export const NUMBERS = Object.fromEntries(ALL.map(([name, { number }]) => [name, number]))
