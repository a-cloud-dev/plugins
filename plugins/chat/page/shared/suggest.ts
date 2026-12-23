import { findEmoji } from './emoji.ts'

export type Suggestion = { id: string; label: string; hint: string; next: string }
type Known = { people: readonly string[]; channels: readonly string[]; hint: (command: string) => string }

const MOST = 6

export const COMMANDS = ['available', 'busy', 'dnd', 'brb', 'away', 'offline', 'status', 'dm', 'call', 'meetnow', 'files', 'participants', 'remind', 'topic', 'invite', 'remove', 'rename', 'leavechat', 'mute', 'unmute', 'star', 'me', 'shrug', 'search', 'saved', 'activity', 'teams', 'channels', 'meetings', 'calls', 'people', 'shortcuts'] as const

const plain = (text: string): string => text.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '')

const picked = (names: readonly string[], typed: string): string[] => {
  const wanted = plain(typed)
  const starts = names.filter((name) => plain(name).startsWith(wanted))
  const parts = names.filter((name) => !starts.includes(name) && plain(name).split(/[\s-]/).some((part) => part.startsWith(wanted)))
  return [...starts, ...parts].slice(0, MOST)
}

export function suggestions(text: string, known: Known): Suggestion[] {
  const command = /^\/([a-z]*)$/i.exec(text)
  if (command) {
    return COMMANDS.filter((name) => name.startsWith((command[1] ?? '').toLowerCase()))
      .slice(0, MOST)
      .map((name) => ({ id: name, label: `/${name}`, hint: known.hint(name), next: `/${name} ` }))
  }
  const [, start = '', sign = '', typed = ''] = /^([\s\S]*?(?:^|[\s(]))([@#:])([^\s@#:][^@#:]{0,40}|)$/u.exec(text) ?? []
  if (sign === '@') {
    return picked([...known.people, 'everyone', 'channel'], typed).map((name) => ({ id: name, label: `@${name}`, hint: '', next: `${start}@${name} ` }))
  }
  if (sign === '#') return picked(known.channels, typed).map((name) => ({ id: name, label: `#${name}`, hint: '', next: `${start}#${name} ` }))
  if (sign === ':' && typed.length > 1 && !typed.includes(' ')) return findEmoji(typed, MOST).map(({ sign: emoji, names }) => ({ id: emoji, label: `${emoji} ${names[0] ?? ''}`, hint: '', next: `${start}${emoji} ` }))
  return []
}

export const needsPick = (text: string, offered: Suggestion[]): Suggestion | undefined => {
  const [first] = offered
  if (!first) return undefined
  const isDone = offered.some((one) => one.next.trimEnd() === text.trimEnd())
  return isDone ? undefined : first
}
