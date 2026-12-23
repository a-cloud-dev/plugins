type Row = Record<string, string>
type Day = { year: number; month: number; day: number }

export class UnreadableCsv extends Error {}

const two = (value: number) => String(value).padStart(2, '0')

export function cells(text: string): string[][] {
  const first = text.slice(0, text.search(/[\r\n]|$/))
  const split = first.split(';').length > first.split(',').length ? ';' : ','
  const rows: string[][] = []
  let row: string[] = []
  let cell = ''
  let isQuoted = false
  const endRow = () => {
    row.push(cell)
    if (row.some((held) => held.trim() !== '')) rows.push(row)
    row = []
    cell = ''
  }
  for (let at = 0; at < text.length; at += 1) {
    const letter = text[at] ?? ''
    if (isQuoted) {
      if (letter !== '"') cell += letter
      else if (text[at + 1] === '"') {
        cell += '"'
        at += 1
      } else isQuoted = false
    } else if (letter === '"') isQuoted = true
    else if (letter === split) {
      row.push(cell)
      cell = ''
    } else if (letter === '\n') endRow()
    else if (letter !== '\r') cell += letter
  }
  endRow()
  return rows
}

function parseDay(text: string, isDayFirst: boolean): Day | null {
  const iso = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(text)
  const dotted = /^(\d{1,2})\.(\d{1,2})\.(\d{4})$/.exec(text)
  const slashed = /^(\d{1,2})[/-](\d{1,2})[/-](\d{4})$/.exec(text)
  const [year, month, day] = iso ? [iso[1], iso[2], iso[3]] : dotted ? [dotted[3], dotted[2], dotted[1]] : slashed ? (isDayFirst ? [slashed[3], slashed[2], slashed[1]] : [slashed[3], slashed[1], slashed[2]]) : []
  const found = { year: Number(year), month: Number(month), day: Number(day) }
  const real = new Date(Date.UTC(found.year, found.month - 1, found.day))
  return real.getUTCMonth() === found.month - 1 && real.getUTCDate() === found.day ? found : null
}

function parseTime(text: string): number | null {
  const found = /^(\d{1,2}):(\d{2})(?::\d{2})?\s*(am|pm)?$/i.exec(text)
  if (!found) return null
  const half = found[3]?.toLowerCase()
  const hour = half ? (Number(found[1]) % 12) + (half === 'pm' ? 12 : 0) : Number(found[1])
  const minute = Number(found[2])
  return hour < 24 && minute < 60 ? hour * 60 + minute : null
}

const instant = ({ year, month, day }: Day, minute: number) => Date.UTC(year, month - 1, day, 0, minute)

function stamp(ms: number, isDay: boolean): string {
  const at = new Date(ms)
  const date = `${at.getUTCFullYear()}${two(at.getUTCMonth() + 1)}${two(at.getUTCDate())}`
  return isDay ? date : `${date}T${two(at.getUTCHours())}${two(at.getUTCMinutes())}00`
}

function escaped(text: string): string {
  return text.trim().replace(/([\\;,])/g, '\\$1').replace(/\r?\n/g, '\\n')
}

function uidOf(parts: readonly string[]): string {
  let low = 7
  let high = 11
  for (const letter of parts.join('\u0001')) {
    low = (low * 31 + letter.charCodeAt(0)) % 4294967291
    high = (high * 131 + letter.charCodeAt(0)) % 4294967279
  }
  return `csv-${low.toString(36)}${high.toString(36)}`
}

function eventOf(row: Row, isDayFirst: boolean, zone: string, taken: Map<string, number>): string[] | null {
  const from = parseDay(row['start date'] ?? '', isDayFirst)
  const title = row.subject ?? ''
  if (!from || title === '') return null
  const to = parseDay(row['end date'] ?? '', isDayFirst) ?? from
  const begin = parseTime(row['start time'] ?? '')
  const isDay = begin === null || (row['all day event'] ?? '').toLowerCase() === 'true'
  const start = instant(from, isDay ? 0 : begin)
  const told = isDay ? instant(to, 1440) : instant(to, parseTime(row['end time'] ?? '') ?? begin + 60)
  const end = told > start ? told : start + (isDay ? 1440 : 60) * 60_000
  const base = uidOf([title, String(start), String(isDay), row.location ?? ''])
  const count = (taken.get(base) ?? 0) + 1
  taken.set(base, count)
  const kind = isDay ? ';VALUE=DATE' : `;TZID=${zone}`
  return [
    'BEGIN:VEVENT',
    `UID:${count > 1 ? `${base}-${count}` : base}`,
    'DTSTAMP:19700101T000000Z',
    `DTSTART${kind}:${stamp(start, isDay)}`,
    `DTEND${kind}:${stamp(end, isDay)}`,
    `SUMMARY:${escaped(title)}`,
    ...(row.location ? [`LOCATION:${escaped(row.location)}`] : []),
    ...(row.description ? [`DESCRIPTION:${escaped(row.description)}`] : []),
    ...((row.private ?? '').toLowerCase() === 'true' ? ['CLASS:PRIVATE'] : []),
    'END:VEVENT',
  ]
}

export function icsOfCsv(text: string, zone: string): { ics: string; skipped: number } {
  const [head = [], ...body] = cells(text.replace(/^\uFEFF/, ''))
  const names = head.map((name) => name.trim().toLowerCase())
  if (!names.includes('subject') || !names.includes('start date')) throw new UnreadableCsv('no subject or start date')
  const rows = body.map((row): Row => Object.fromEntries(names.map((name, at) => [name, (row[at] ?? '').trim()])))
  const readable = (dayFirst: boolean) => rows.flatMap((row) => [row['start date'], row['end date']]).filter((date) => parseDay(date ?? '', dayFirst)).length
  const isDayFirst = readable(true) > readable(false)
  const taken = new Map<string, number>()
  const events = rows.map((row) => eventOf(row, isDayFirst, zone, taken))
  const good = events.filter((event): event is string[] => event !== null)
  return { ics: ['BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//a.cloud//Calendar//EN', ...good.flat(), 'END:VCALENDAR', ''].join('\r\n'), skipped: events.length - good.length }
}
