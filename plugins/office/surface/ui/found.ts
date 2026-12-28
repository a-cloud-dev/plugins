import type { Words } from '../core/words.ts'
import { controlsOf, type Action, type Tab } from './ribbon.ts'

export type Command = { action: Action; place: Words; among: number }

const plain = (text: string): string => text.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '')
const whole = ([english, german]: Words): Words => [english, german.replaceAll('\u00AD', '')]
const sameAs = (action: Action): string => `${action.id}:${JSON.stringify(action.params ?? null)}`

export function commandsOf(tabs: readonly Tab[]): Command[] {
  const held = new Map<string, Command>()
  const add = (action: Action, place: Words, among = 0) => {
    if (action.id && !held.has(sameAs(action))) held.set(sameAs(action), { action: { ...action, words: whole(action.words) }, place, among })
  }
  for (const tab of tabs) {
    for (const group of tab.groups) {
      if (group.dialog) add(group.dialog, tab.words)
      for (const control of group.blocks.flatMap(controlsOf)) {
        if (control.kind === 'own') continue
        if (control.kind === 'button' || control.main) add(control, tab.words)
        if (control.kind !== 'menu') continue
        const offered = control.items.flatMap((item) => ('id' in item ? [item] : 'draw' in item ? (item.offers ?? []) : []))
        for (const item of offered) add({ ...item, words: [`${control.words[0]}: ${item.words[0]}`, `${control.words[1]}: ${item.words[1]}`] }, tab.words, control.items.length)
      }
    }
  }
  return [...held.values()]
}

export const foremost = (commands: readonly Command[], most: number): Command[] => [...commands].sort((a, b) => a.among - b.among).slice(0, most)

export type Numbered = Command & { key: string }

export function numbered(): { of: (commands: readonly Command[]) => Numbered[] } {
  const numbers = new Map<string, string>()
  const numberOf = (action: Action): string => {
    const known = numbers.get(sameAs(action))
    if (known) return known
    const made = `c${numbers.size}`
    numbers.set(sameAs(action), made)
    return made
  }
  return { of: (commands) => commands.map((command) => ({ ...command, key: numberOf(command.action) })) }
}

export function search(commands: readonly Command[], wanted: string, german: boolean): Command[] {
  const parts = plain(wanted).split(/\s+/).filter(Boolean)
  if (parts.length === 0) return []
  const rank = ({ action }: Command): number => {
    const [own, other] = german ? [action.words[1], action.words[0]] : action.words
    const text = plain(own)
    if (parts.every((part) => text.split(/[\s:-]+/).some((word) => word.startsWith(part)))) return text.startsWith(parts[0] ?? '') ? 0 : 1
    if (parts.every((part) => text.includes(part))) return 2
    return parts.every((part) => plain(other).includes(part)) ? 3 : 9
  }
  return commands
    .map((command) => ({ command, at: rank(command) }))
    .filter(({ at }) => at < 9)
    .sort((a, b) => a.at - b.at || a.command.action.words[0].length - b.command.action.words[0].length)
    .slice(0, 9)
    .map(({ command }) => command)
}

export function tips(labels: readonly string[]): string[] {
  const letters = labels.map((label) => plain(label).replace(/[^a-z0-9]/g, ''))
  const size = labels.length > 20 ? 2 : 1
  const used = new Set<string>()
  const spare = [...'abcdefghijklmnopqrstuvwxyz0123456789']
  return letters.map((word) => {
    const first = word[0] ?? 'x'
    const wished = size === 1 ? [...word, ...spare] : [...word.slice(1), ...spare].map((letter) => first + letter)
    const tip = wished.find((code) => !used.has(code)) ?? spare.flatMap((a) => spare.map((b) => a + b)).find((code) => !used.has(code)) ?? ''
    used.add(tip)
    return tip.toUpperCase()
  })
}
