import { pageKeys } from './keys.ts'

export type Told = readonly [string, string]

const EVERYWHERE: Told[] = [
  ['mod+g', 'keys.jump'],
  ['alt+n', 'message.new'],
  ['mod+alt+e', 'nav.search'],
  ['mod+f', 'keys.searchHere'],
  ['mod+shift+1', 'nav.activity'],
  ['mod+shift+2', 'nav.chat'],
  ['mod+shift+3', 'nav.teams'],
  ['mod+shift+4', 'nav.meetings'],
  ['mod+shift+5', 'nav.calls'],
  ['alt+up', 'keys.next'],
  ['alt+down', 'keys.next'],
  ['alt+shift+up', 'keys.nextUnread'],
  ['alt+shift+down', 'keys.nextUnread'],
  ['mod+alt+u', 'keys.unreadOnly'],
  ['mod+alt+z', 'keys.clearFilter'],
  ['shift+escape', 'unreads.all'],
  ['escape', 'keys.read'],
  ['alt+shift+l', 'keys.focusList'],
  ['alt+shift+m', 'keys.focusMessages'],
  ['alt+shift+r', 'keys.focusWriting'],
  ['alt+j', 'feed.newest'],
  ['alt+shift+a', 'call.accept'],
  ['mod+shift+d', 'call.decline'],
  ['mod+.', 'keys.title'],
]

const WRITING: Told[] = [
  ['enter', 'keys.send'],
  ['shift+enter', 'keys.line'],
  ['mod+shift+x', 'write.large'],
  ['mod+enter', 'keys.sendLarge'],
  ['up', 'keys.editLast'],
  ['alt+r', 'keys.answerLast'],
  ['mod+alt+r', 'keys.reactLast'],
  ['alt+shift+o', 'write.attach'],
  ['mod+b', 'write.bold'],
  ['mod+i', 'write.italic'],
  ['mod+e', 'write.code'],
]

export const MESSAGE_KEYS: Told[] = [
  ['t', 'thread.answer'],
  ['q', 'quote.answer'],
  ['r', 'react.more'],
  ['e', 'message.edit'],
  ['f', 'forward'],
  ['x', 'choose.do'],
  ['a', 'save.do'],
  ['m', 'remind.do'],
  ['p', 'pin.do'],
  ['u', 'unread.do'],
  ['l', 'message.link'],
  ['c', 'message.copy'],
  ['delete', 'message.delete'],
]

export const TALK_KEYS: Told[] = [...EVERYWHERE, ...WRITING]

export const toldGroups: [string, Told[]][] = [['keys.everywhere', EVERYWHERE], ['keys.writing', WRITING], ['keys.message', MESSAGE_KEYS]]

export const allGroups = (calendar: boolean): [string, Told[]][] => [...toldGroups, ['keys.lists', pageKeys(calendar).map(([keys, , label]): Told => [keys, label])]]

const SIGNS: Record<string, string> = { mod: 'Ctrl/⌘', alt: 'Alt', shift: '⇧', enter: 'Enter', escape: 'Esc', delete: 'Del', up: '↑', down: '↓' }

const signOf = (keys: string): string => keys.split('+').map((part) => SIGNS[part] ?? part.toUpperCase()).join(' ')

export function shownKeys(keys: Told[]): Told[] {
  const rows = new Map<string, string[]>()
  for (const [pressed, label] of keys) rows.set(label, [...(rows.get(label) ?? []), signOf(pressed)])
  return [...rows].map(([label, signs]): Told => [signs.join(' / '), label])
}
