import type { Words } from '../core/words.ts'
import type { Judged, RULES } from './rules.ts'

export type Pressed = { rules: Judged[]; fonts: string[]; spots: string[]; mixable: boolean; coarsest: number | null; unmeasured: number }

export const PRESS: typeof RULES = {
  fonts: { words: ['Fonts missing from the file', 'Schriften, die in der Datei fehlen'], help: ['The printer may not have these fonts and would put others in. The copy below gets the usual ones, such as Helvetica and Times, put in.', 'Die Druckerei hat diese Schriften vielleicht nicht und setzt andere ein. In die Kopie unten kommen die üblichen hinein, etwa Helvetica und Times.'] },
  coarse: { words: ['Coarse pictures', 'Grobe Bilder'], help: ['Below 150 dots an inch single dots are seen. Show the picture smaller or take a larger one.', 'Unter 150 Punkten je Zoll sieht man einzelne Bildpunkte. Zeig das Bild kleiner oder nimm ein größeres.'] },
  soft: { words: ['Slightly soft pictures', 'Etwas weiche Bilder'], help: ['Between 150 and 300 dots an inch: fine for a poster, a little soft in a brochure.', 'Zwischen 150 und 300 Punkten je Zoll: für ein Plakat gut, in einem Heft etwas weich.'] },
  bleed: { words: ['Bleed too narrow', 'Beschnitt zu knapp'], help: ['Colour should run about 3 mm past the edge to be cut, or a white line may show. The copy below can add it.', 'Farbe sollte rund 3 mm über die Schnittkante laufen, sonst kann ein weißer Rand bleiben. Die Kopie unten kann ihn ergänzen.'] },
  trim: { words: ['Pages without a cutting edge', 'Seiten ohne Schnittkante'], help: ['Does colour reach the edge of the page? Then the printer needs a file with bleed, the copy below can add it. Otherwise all is well.', 'Reicht Farbe bis an den Seitenrand? Dann braucht die Druckerei eine Datei mit Beschnitt, die Kopie unten kann ihn ergänzen. Sonst ist alles gut.'] },
  thin: { words: ['Lines that are too thin', 'Zu feine Linien'], help: ['Lines below 0.2 points can break up or vanish in print, although the screen shows them.', 'Linien unter 0,2 Punkt können im Druck abreißen oder fehlen, obwohl der Bildschirm sie zeigt.'] },
  sizes: { words: ['Pages of different sizes', 'Seiten verschiedener Größe'], help: ['These pages differ from the first. Is that meant? A booklet needs one size.', 'Diese Seiten sind anders groß als die erste. Ist das gewollt? Ein Heft braucht eine Größe.'] },
  overprint: { words: ['Ink printed over ink', 'Farbe über Farbe gedruckt'], help: ['Here one ink may be printed over another instead of leaving it out. Is that meant?', 'Hier wird eine Farbe womöglich über eine andere gedruckt, statt sie auszusparen. Ist das gewollt?'] },
  locked: { words: ['Protected by a password', 'Mit Passwort geschützt'], help: ['Many printers cannot open such a file. Take the password off under "Protect" before you send it.', 'Viele Druckereien können so eine Datei nicht öffnen. Nimm das Passwort unter „Schützen“ heraus, bevor du sie schickst.'] },
  screen: { words: ['Colours made for the screen', 'Farben für den Bildschirm'], help: ['Red, green and blue are turned into printing inks and can look duller on paper. Ask the printer whether they do that or want the file in printing inks.', 'Rot, Grün und Blau werden in Druckfarben umgerechnet und wirken auf Papier oft matter. Frag die Druckerei, ob sie das übernimmt oder die Datei in Druckfarben braucht.'] },
  heavy: { words: ['Very much ink in one place', 'Sehr viel Farbe an einer Stelle'], help: ['More than 300 % of ink dries badly and can smear. Ask the printer how much its paper takes.', 'Mehr als 300 % Farbauftrag trocknet schlecht und kann verschmieren. Frag die Druckerei, wie viel ihr Papier verträgt.'] },
  tiny: { words: ['Very small text', 'Sehr kleine Schrift'], help: ['Text below 5 points is hard to read on paper, above all in a light colour.', 'Schrift unter 5 Punkt ist auf Papier schwer zu lesen, vor allem in einer hellen Farbe.'] },
  notes: { words: ['Comments in the file', 'Kommentare in der Datei'], help: ['Some printers print them along. Delete them, or ask before you send the file.', 'Manche Druckereien drucken sie mit. Lösch sie oder frag nach, bevor du die Datei schickst.'] },
  spots: { words: ['Special inks', 'Sonderfarben'], help: ['Each special ink costs a plate of its own. If they are not meant, they can be mixed from the four printing inks.', 'Jede Sonderfarbe braucht eine eigene Druckplatte. Sind sie nicht gewollt, lassen sie sich aus den vier Druckfarben mischen.'] },
}

const ON_EVERY = ['trim', 'screen']

export function quieted(rules: Judged[], pages: number): Judged[] {
  return rules.map((rule) => (ON_EVERY.includes(rule.rule) && rule.count === pages ? { ...rule, places: [] } : rule))
}

export function lacksBleed(rules: Judged[]): 'narrow' | 'unset' | 'no' {
  const is = (name: string, status: Judged['status']) => rules.some((rule) => rule.rule === name && rule.status === status)
  if (is('bleed', 'failed')) return 'narrow'
  return is('trim', 'manual') ? 'unset' : 'no'
}

export function verdict(rules: Judged[]): Words {
  const wrong = rules.filter((rule) => rule.status === 'failed').length
  const look = rules.filter((rule) => rule.status === 'manual').length
  if (wrong > 0) return [wrong === 1 ? 'One thing would spoil the print.' : `${wrong} things would spoil the print.`, wrong === 1 ? 'Ein Punkt würde den Druck verderben.' : `${wrong} Punkte würden den Druck verderben.`]
  if (look > 0) return ['Nothing in the way of printing. Look at the points below yourself.', 'Dem Druck steht nichts im Weg. Die Punkte darunter sieh dir selbst an.']
  return ['Ready for the printer.', 'Bereit für die Druckerei.']
}
