import type { Words } from '../../core/words.ts'

const GERMAN: Readonly<Record<string, string>> = {
  'arrow-up': 'Pfeil nach oben', 'arrow-down': 'Pfeil nach unten', 'arrow-left': 'Pfeil nach links', 'arrow-right': 'Pfeil nach rechts', 'chevron-right': 'Winkel', 'undo-2': 'Rückgängig', 'refresh-cw': 'Neu laden', move: 'Verschieben',
  check: 'Haken', x: 'Kreuz', plus: 'Plus', minus: 'Minus', star: 'Stern', heart: 'Herz', flag: 'Fahne', bookmark: 'Lesezeichen', award: 'Auszeichnung', 'thumbs-up': 'Daumen hoch', 'circle-check': 'Haken im Kreis', 'triangle-alert': 'Warnung',
  user: 'Person', users: 'Personen', 'circle-user': 'Konto', hand: 'Hand', calendar: 'Kalender', clock: 'Uhr', hourglass: 'Sanduhr', timer: 'Stoppuhr', mail: 'E-Mail', phone: 'Telefon', 'message-circle': 'Nachricht', bell: 'Glocke', megaphone: 'Megafon', 'at-sign': 'Erwähnung',
  'chart-column': 'Säulendiagramm', 'chart-bar': 'Balkendiagramm', 'chart-pie': 'Kreisdiagramm', 'trending-up': 'Trend', target: 'Ziel', lightbulb: 'Idee', presentation: 'Präsentation', file: 'Datei', folder: 'Ordner', 'file-text': 'Dokument', paperclip: 'Büroklammer', clipboard: 'Klemmbrett', link: 'Link', download: 'Herunterladen', 'share-2': 'Teilen',
  house: 'Haus', 'map-pin': 'Ort', globe: 'Weltkugel', building: 'Gebäude', compass: 'Kompass', briefcase: 'Aktentasche', image: 'Bild', camera: 'Kamera', play: 'Wiedergabe', clapperboard: 'Filmklappe', music: 'Musik', settings: 'Einstellungen', search: 'Suche', info: 'Information', 'circle-alert': 'Hinweis', lock: 'Schloss', key: 'Schlüssel', zap: 'Blitz', sun: 'Sonne', moon: 'Mond', cloud: 'Wolke',
}

export const SIGN_KINDS: Readonly<Record<string, Words>> = {
  Arrows: ['Arrows', 'Pfeile'],
  Marks: ['Marks', 'Zeichen'],
  People: ['People', 'Menschen'],
  Time: ['Time', 'Zeit'],
  Communication: ['Communication', 'Kommunikation'],
  Charts: ['Charts', 'Zahlen und Ziele'],
  Files: ['Files', 'Dateien'],
  Places: ['Places', 'Orte'],
  Media: ['Media', 'Medien'],
  Objects: ['Objects', 'Gegenstände'],
}

export const signWords = (name: string, label: string): Words => [label, GERMAN[name] ?? label]
