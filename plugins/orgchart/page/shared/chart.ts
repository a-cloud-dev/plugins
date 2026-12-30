export type Columns = {
  ids: number[]
  leads: number[]
  seconds: number[]
  names: string[]
  titles: number[]
  departments: number[]
  places: number[]
  roles: number[]
  words: string[]
  mine: number[]
  total: number
  stamp: number
}

export type Seat = {
  id: number
  at: number
  people: string[]
  label: string
  title: string
  department: string
  place: string
  roles: string[]
  lead: Seat | null
  second: Seat | null
  team: Seat[]
  below: number
  depth: number
  isMine: boolean
}

export type Chart = { seats: Seat[]; tops: Seat[]; byId: Map<number, Seat> }

export type Department = { name: string; count: number; open: number; leads: Seat | null; within: string }

function linked(columns: Columns, seats: Seat[]): Seat[] {
  const tops: Seat[] = []
  for (const seat of seats) {
    const lead = seats[columns.leads[seat.at] ?? -1] ?? null
    seat.lead = lead
    seat.second = seats[columns.seconds[seat.at] ?? -1] ?? null
    if (lead) lead.team.push(seat)
    else tops.push(seat)
  }
  for (const at of columns.mine) {
    const seat = seats[at]
    if (seat) seat.isMine = true
  }
  return tops
}

export function preorder(tops: readonly Seat[], isOpen: (seat: Seat) => boolean = () => true): Seat[] {
  const found: Seat[] = []
  const waiting = [...tops].reverse()
  for (let seat = waiting.pop(); seat; seat = waiting.pop()) {
    found.push(seat)
    if (isOpen(seat)) waiting.push(...seat.team.toReversed())
  }
  return found
}

export function joined(first: Columns, next: Columns): Columns {
  const moved = (list: number[]) => list.map((at) => at + first.words.length)
  return {
    ...first,
    ids: [...first.ids, ...next.ids],
    leads: [...first.leads, ...next.leads],
    seconds: [...first.seconds, ...next.seconds],
    names: [...first.names, ...next.names],
    titles: [...first.titles, ...moved(next.titles)],
    departments: [...first.departments, ...moved(next.departments)],
    places: [...first.places, ...moved(next.places)],
    roles: [...first.roles, ...moved(next.roles)],
    words: [...first.words, ...next.words],
    mine: [...first.mine, ...next.mine],
  }
}

export function chartOf(columns: Columns): Chart {
  const word = (list: number[], at: number) => columns.words[list[at] ?? 0] ?? ''
  const seats = columns.ids.map((id, at): Seat => {
    const name = columns.names[at] ?? ''
    const people = name === '' ? [] : name.split('\n')
    const title = word(columns.titles, at)
    return { id, at, people, label: people.join(', ') || title, title, department: word(columns.departments, at), place: word(columns.places, at), roles: word(columns.roles, at).split('\n').filter(Boolean), lead: null, second: null, team: [], below: 0, depth: 0, isMine: false }
  })
  const tops = linked(columns, seats)
  const order = preorder(tops)
  for (const seat of order) seat.depth = seat.lead ? seat.lead.depth + 1 : 0
  for (const seat of order.reverse()) if (seat.lead) seat.lead.below += seat.below + 1
  return { seats, tops, byId: new Map(seats.map((seat) => [seat.id, seat])) }
}

export function above(seat: Seat): Seat[] {
  const chain: Seat[] = []
  for (let lead = seat.lead; lead; lead = lead.lead) chain.unshift(lead)
  return chain
}

export function around(seat: Seat): Seat[] {
  let shown = seat
  for (let lead = seat.lead; lead; lead = lead.lead) shown = { ...lead, team: lead === seat.lead ? lead.team : [shown] }
  return [shown]
}

export const isBelow = (seat: Seat, top: Seat): boolean => {
  for (let at: Seat | null = seat; at; at = at.lead) if (at === top) return true
  return false
}

const plain = (text: string) => text.toLocaleLowerCase().normalize('NFD').replace(/\p{M}/gu, '').replaceAll('ß', 'ss')

const scoreOf = (seat: Seat, words: string[]): number => {
  const names = plain(seat.people.join(' '))
  const all = [names, plain(seat.title), plain(seat.department), plain(seat.roles.join(' '))]
  if (!words.every((word) => all.some((text) => text.includes(word)))) return 0
  const begins = (text: string) => words.every((word) => ` ${text}`.includes(` ${word}`))
  if (names !== '' && begins(names)) return 4
  if (begins(all[1] ?? '')) return 3
  return begins(all.join(' ')) ? 2 : 1
}

export function search(seats: readonly Seat[], typed: string): Seat[] {
  const words = plain(typed).split(/\s+/).filter(Boolean)
  if (words.length === 0) return []
  const found = seats.map((seat) => ({ seat, score: scoreOf(seat, words) })).filter(({ score }) => score > 0)
  return found.sort((one, other) => other.score - one.score || one.seat.depth - other.seat.depth || one.seat.at - other.seat.at).map(({ seat }) => seat)
}

export function departmentsOf(chart: Chart, locale: string): Department[] {
  const all = new Map<string, Department>()
  for (const seat of chart.seats) {
    const held = all.get(seat.department) ?? { name: seat.department, count: 0, open: 0, leads: null, within: '' }
    if (seat.people.length === 0) held.open += 1
    held.count += seat.people.length
    if (held.leads === null || seat.depth < held.leads.depth) held.leads = seat
    all.set(seat.department, held)
  }
  for (const one of all.values()) {
    const over = one.leads?.lead?.department ?? ''
    one.within = over === one.name ? '' : over
  }
  const order = new Intl.Collator(locale, { numeric: true })
  return [...all.values()].sort((one, other) => Number(one.name === '') - Number(other.name === '') || order.compare(one.name, other.name))
}
