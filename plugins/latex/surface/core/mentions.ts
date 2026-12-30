import type { Asking } from './asking.ts'
import { isRecord, text } from './fields.ts'
import { Store } from './store.ts'

export type Reader = { id: string; name: string }

const MOST_SHOWN = 6
const FRESH = 60_000

export function readersIn(value: unknown): Reader[] {
  return Array.isArray(value) ? value.filter(isRecord).map((one) => ({ id: text(one.id), name: text(one.name) })) : []
}

export function suggested(value: string, head: number, readers: readonly Reader[]): { from: number; people: Reader[] } | null {
  const asked = /(?:^|[\s(])@([^@\n]{0,60})$/u.exec(value.slice(0, head))?.[1]
  if (asked === undefined) return null
  const words = asked.toLowerCase()
  const people = readers.filter(({ name }) => name.toLowerCase() !== words && (name.toLowerCase().startsWith(words) || name.toLowerCase().includes(` ${words}`)))
  return { from: head - asked.length - 1, people: people.slice(0, MOST_SHOWN) }
}

export function withName(value: string, from: number, head: number, name: string): { value: string; caret: number } {
  const before = `${value.slice(0, from)}@${name} `
  return { value: before + value.slice(head).trimStart(), caret: before.length }
}

export type Part = { words: string; isName: boolean }

export function partsOf(body: string, readers: readonly Reader[]): Part[] {
  const names = readers.map(({ name }) => name).filter(Boolean).toSorted((one, other) => other.length - one.length)
  const parts: Part[] = []
  let plain = ''
  const close = () => (plain && parts.push({ words: plain, isName: false }), (plain = ''))
  for (let at = 0; at < body.length; ) {
    const name = body[at] === '@' ? names.find((one) => body.startsWith(one, at + 1) && !/^[\p{L}\p{N}]/u.test(body.slice(at + 1 + one.length))) : undefined
    if (name === undefined) {
      plain += body[at]
      at += 1
      continue
    }
    close()
    parts.push({ words: `@${name}`, isName: true })
    at += name.length + 1
  }
  close()
  return parts
}

export function mentionedIn(body: string, readers: readonly Reader[]): string[] {
  const named = new Set(partsOf(body, readers).flatMap(({ words, isName }) => (isName ? [words.slice(1)] : [])))
  return readers.flatMap(({ id, name }) => (named.has(name) ? [id] : []))
}

export class Readers {
  readonly found = new Store<readonly Reader[]>([])
  private asked = 0

  constructor(private readonly asking: Asking) {}

  ask(): void {
    if (Date.now() - this.asked < FRESH) return
    this.asked = Date.now()
    void this.asking.ask('readers', {}).then(({ done, data }) => (done ? this.found.set(readersIn(data)) : (this.asked = 0)))
  }
}
