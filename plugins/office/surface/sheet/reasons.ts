import type { Words } from '../core/words.ts'

type Near = { at: string; how: 'text' | 'number' | 'spaces' }
type Why =
  | { kind: 'text'; at: string | null; text: string }
  | { kind: 'zero'; at: string | null; empty: boolean; part: string }
  | { kind: 'numberless'; at: string | null }
  | { kind: 'missing'; what: string; from?: string | null; in?: string | null; near?: Near | null }
  | { kind: 'function'; name: string; close: string | null }
  | { kind: 'name'; name: string }
  | { kind: 'narrow'; at: string; has: number; wanted: string; rows: boolean }
  | { kind: 'gone' | 'typed' }
  | { kind: 'other'; function: string | null }

export type Reason = { error: string; at: string | null; why: Why }

const NEAR: Record<Near['how'], (at: string) => Words> = {
  text: (at) => [` It stands in ${at}, but as text.`, ` In ${at} steht es, aber als Text.`],
  number: (at) => [` It stands in ${at}, but as a number.`, ` In ${at} steht es, aber als Zahl.`],
  spaces: (at) => [` ${at} differs only by a space.`, ` In ${at} ist nur ein Leerzeichen anders.`],
}

const OTHER: Record<string, Words> = {
  '#NUM!': ['There is no such number: it is too large, or there is no result for these values.', 'Diese Zahl gibt es nicht: Sie ist zu groß, oder für diese Werte gibt es kein Ergebnis.'],
  '#SPILL!': ['The results need more cells, and something is in the way.', 'Die Ergebnisse brauchen mehr Zellen, und dort steht schon etwas.'],
  '#NULL!': ['The two areas have no cell in common.', 'Die beiden Bereiche haben keine gemeinsame Zelle.'],
}
const ENGLISH: Record<string, string> = { '#ZAHL!': '#NUM!', '#ÜBERLAUF!': '#SPILL!' }

function missing(why: Extract<Why, { kind: 'missing' }>): Words {
  if (!why.what && why.from) return [`${why.from}, the cell to look for, is empty.`, `${why.from}, die gesuchte Zelle, ist leer.`]
  const place: Words = why.in ? [` in ${why.in}`, ` in ${why.in}`] : ['', '']
  const near: Words = why.near ? NEAR[why.near.how](why.near.at) : ['', '']
  return [`“${why.what}” is not found${place[0]}.${near[0]}`, `„${why.what}“ kommt${place[1]} nicht vor.${near[1]}`]
}

function zero({ at, empty, part }: Extract<Why, { kind: 'zero' }>): Words {
  if (!at) return [`${part} is 0, and nothing can be divided by 0.`, `${part} ergibt 0, und durch 0 lässt sich nicht teilen.`]
  return empty ? [`This divides by ${at}, and that cell is empty.`, `Hier wird durch ${at} geteilt, und diese Zelle ist leer.`] : [`This divides by ${at}, and that is 0.`, `Hier wird durch ${at} geteilt, und dort steht 0.`]
}

export function because({ error, why }: Reason): Words {
  switch (why.kind) {
    case 'text':
      return why.at ? [`${why.at} holds “${why.text}”. That is text, not a number.`, `In ${why.at} steht „${why.text}“. Das ist Text, keine Zahl.`] : [`“${why.text}” is text, not a number.`, `„${why.text}“ ist Text, keine Zahl.`]
    case 'zero':
      return zero(why)
    case 'numberless':
      return why.at ? [`There is no number in ${why.at}.`, `In ${why.at} steht keine Zahl.`] : ['There is no number to work with.', 'Es gibt keine Zahl zum Rechnen.']
    case 'missing':
      return missing(why)
    case 'function':
      return [`There is no function ${why.name}.${why.close ? ` Did you mean ${why.close}?` : ''}`, `Die Funktion ${why.name} gibt es nicht.${why.close ? ` Meinst du ${why.close}?` : ''}`]
    case 'name':
      return [`“${why.name}” is not a known name. Text needs quotation marks: "${why.name}"`, `„${why.name}“ ist kein bekannter Name. Text braucht Anführungszeichen: "${why.name}"`]
    case 'narrow':
      return why.rows ? [`${why.at} has only ${why.has} rows, asked for is row ${why.wanted}.`, `${why.at} hat nur ${why.has} Zeilen, gefragt ist Zeile ${why.wanted}.`] : [`${why.at} has only ${why.has} columns, asked for is column ${why.wanted}.`, `${why.at} hat nur ${why.has} Spalten, gefragt ist Spalte ${why.wanted}.`]
    case 'gone':
      return ['A cell this formula used was deleted.', 'Eine Zelle, die diese Formel brauchte, wurde gelöscht.']
    case 'typed':
      return ['This error was typed in, no formula made it.', 'Dieser Fehler wurde so eingegeben, keine Formel hat ihn erzeugt.']
    case 'other': {
      const known = OTHER[ENGLISH[error] ?? error]
      if (known) return known
      return why.function ? [`${why.function} cannot work with these values.`, `${why.function} kann mit diesen Werten nicht rechnen.`] : ['The formula cannot be worked out like this.', 'So lässt sich die Formel nicht berechnen.']
    }
  }
}

export function culprit({ at, why }: Reason): string | null {
  if (at) return at
  if (why.kind === 'missing') return why.near?.at ?? why.in ?? null
  return why.kind === 'text' || why.kind === 'zero' || why.kind === 'numberless' ? why.at : null
}
