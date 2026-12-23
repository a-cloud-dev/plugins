const MOST_CHARS = 200_000
const BLOCK = /BEGIN:(VEVENT|VTIMEZONE)\r?\n[\s\S]*?\r?\nEND:\1\r?\n?/g

const wrap = (zones: string, events: string) => `BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//a.cloud//Calendar//EN\r\n${zones}${events}END:VCALENDAR\r\n`

const uidOf = (event: string) => /^UID[^:\r\n]*:(.*(?:\r?\n[ \t].*)*)/m.exec(event)?.[1]?.replace(/\r?\n[ \t]/g, '').trim() ?? ''

export function partsOf(text: string): string[] {
  if (text.length <= MOST_CHARS) return [text]
  const blocks = [...text.matchAll(BLOCK)].map((match) => ({ kind: match[1], text: match[0].endsWith('\n') ? match[0] : `${match[0]}\r\n` }))
  const zones = blocks.filter((block) => block.kind === 'VTIMEZONE').map((block) => block.text).join('')
  const series = new Map<string, string>()
  for (const { kind, text: event } of blocks) {
    if (kind === 'VEVENT') series.set(uidOf(event), (series.get(uidOf(event)) ?? '') + event)
  }
  const parts: string[] = []
  let held = ''
  for (const events of series.values()) {
    if (held !== '' && zones.length + held.length + events.length > MOST_CHARS) {
      parts.push(wrap(zones, held))
      held = ''
    }
    held += events
  }
  return held === '' ? parts : [...parts, wrap(zones, held)]
}
