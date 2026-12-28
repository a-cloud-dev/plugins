import { icon, type IconName } from '@a-cloud/ui/surface'
import { side } from './marks.ts'
import { face, made, marking, tagged } from './parts.ts'
import type { Action, ListData, ListRow, Tell } from './types.ts'

const ICONS: Record<Action, IconName> = { archive: 'archive', trash: 'trash', delete: 'trash', read: 'eye', snooze: 'clock', inbox: 'inbox', unsnooze: 'inbox' }

function who(row: ListRow, data: ListData): HTMLElement {
  const held = made('span', 'who')
  held.dir = side(row.who)
  held.append(...marking(row.who, data.marked.people))
  if (row.drafts) held.append(made('span', 'draft', `${row.who ? ', ' : ''}${row.drafts}`))
  if (row.count > 1) held.append(made('span', 'count', String(row.count)))
  return held
}

function what(row: ListRow, data: ListData): HTMLElement {
  const held = made('span', 'what')
  held.dir = side(row.subject)
  held.append(...row.labels.map(tagged))
  const subject = made('span', 'subject')
  subject.dir = held.dir
  subject.append(...marking(row.subject, data.marked.subject))
  held.append(subject)
  if (data.previews && row.preview) {
    const preview = made('span', 'preview')
    preview.dir = side(row.preview)
    preview.append(...marking(row.preview, data.marked.text))
    held.append(made('span', 'dash', ' – '), preview)
  }
  return held
}

function when(row: ListRow, data: ListData): HTMLElement {
  const held = made('span', 'when')
  if (row.muted) {
    const sign = made('span', 'muted')
    sign.title = data.words.muted
    sign.append(icon('muted', { size: 14 }))
    held.append(sign)
  }
  if (row.files) held.append(icon('paperclip', { size: 14 }))
  if (row.snoozed) held.append(icon('clock', { size: 14 }))
  const time = made('span', '', row.when)
  time.title = row.full
  held.append(time)
  return held
}

function acts(row: ListRow, data: ListData, tell: Tell): HTMLElement {
  const held = made('span', 'acts')
  if (row.leave) {
    const leave = made('button', 'ac-button ac-text ac-compact leave', data.words.leave)
    leave.type = 'button'
    leave.tabIndex = -1
    leave.addEventListener('click', () => tell('menu', { id: row.id, act: 'leave' }))
    held.append(leave)
  }
  for (const act of data.acts) {
    const button = made('button', 'ac-icon-button ac-large')
    const label = act === 'read' ? (row.unread ? data.words.read : data.words.unread) : data.words[act]
    button.type = 'button'
    button.title = label
    button.tabIndex = -1
    button.setAttribute('aria-label', label)
    button.append(icon(ICONS[act]))
    button.addEventListener('click', () => tell('act', { id: row.id, act: act === 'read' && !row.unread ? 'unread' : act }))
    held.append(button)
  }
  return held
}

function box(row: ListRow, data: ListData, tell: Tell): HTMLElement {
  const held = made('label', 'box')
  if (!data.selectable) return held
  const input = made('input', 'ac-checkbox')
  input.type = 'checkbox'
  input.tabIndex = -1
  input.checked = data.chosen.includes(row.id)
  input.setAttribute('aria-label', `${data.words.choose}: ${row.subject}`)
  input.addEventListener('click', (event) => tell('choose', { id: row.id, shift: event.shiftKey }))
  held.append(face(row.face), input)
  return held
}

function star(row: ListRow, data: ListData, tell: Tell): HTMLElement {
  if (!data.selectable) return made('span', 'star')
  const button = made('button', 'ac-icon-button ac-large star')
  button.type = 'button'
  button.tabIndex = -1
  button.setAttribute('aria-pressed', String(row.starred))
  button.setAttribute('aria-label', `${data.words.star}: ${row.subject}`)
  button.title = row.starred ? data.words.unstar : data.words.star
  button.append(icon('star'))
  button.addEventListener('click', () => tell('act', { id: row.id, act: row.starred ? 'unstar' : 'star' }))
  return button
}

function tiles(row: ListRow, tell: Tell): HTMLElement {
  const held = made('div', 'tiles')
  for (const tile of row.tiles) {
    const button = made('button', 'ac-button ac-compact tile')
    button.type = 'button'
    button.tabIndex = -1
    button.title = tile.name
    button.append(icon('paperclip', { size: 14 }), made('span', '', tile.name))
    button.addEventListener('click', () => tell('file', { id: row.id, act: tile.key }))
    held.append(button)
  }
  const alone = row.tiles.length - 1 + row.further
  if (row.further > 0) held.append(made('span', 'more', `+${row.further}`))
  if (alone > 0) held.append(made('span', 'more alone', `+${alone}`))
  return held
}

export function heading(name: string, data: ListData): HTMLLIElement {
  const line = made('li', 'heading', data.sections[name] ?? '')
  line.setAttribute('role', 'heading')
  line.setAttribute('aria-level', '2')
  return line
}

function under(data: ListData): HTMLElement {
  const held = made('span', 'under')
  if (data.swipe === '') return held
  held.setAttribute('aria-hidden', 'true')
  held.append(icon(ICONS[data.swipe], { size: 20 }), made('span', '', data.words[data.swipe === 'read' ? 'read' : data.swipe]))
  return held
}

function looks(row: ListRow, data: ListData): string {
  const names = ['row']
  if (row.unread) names.push('unread')
  if (data.chosen.includes(row.id)) names.push('chosen')
  if (data.led && data.current === row.id) names.push('current')
  if (data.open === row.id) names.push('open')
  return names.join(' ')
}

export function drawRow(row: ListRow, data: ListData, tell: Tell): HTMLLIElement {
  const line = made('li', looks(row, data))
  line.dataset.id = row.id
  const main = made('button', 'main')
  main.type = 'button'
  main.tabIndex = data.current === row.id ? 0 : -1
  main.setAttribute('aria-label', row.spoken)
  main.append(who(row, data), what(row, data), when(row, data))
  main.addEventListener('click', (event) => (event.shiftKey && data.selectable ? tell('choose', { id: row.id, shift: true }) : tell('open', row.id)))
  const sheet = made('div', 'sheet')
  sheet.append(box(row, data, tell), star(row, data, tell), main, acts(row, data, tell))
  if (row.tiles.length > 0) sheet.append(tiles(row, tell))
  line.append(under(data), sheet)
  return line
}
