import type { SurfaceStore } from '@a-cloud/ui/surface'
import { isRecord } from '../core/fields.ts'

export type Marks = ReadonlyMap<string, { size: number; mark: string }>
export type Stock = [string, Uint8Array][]
type Shelf = Pick<SurfaceStore, 'get' | 'keys' | 'change' | 'clear' | 'lock'>

const PART = 60_000
const AT_ONCE = 200
const FILES = 'file/'
const LAST = 'used/last'

const listOf = (project: string): string => `used/${project}`
const partsOf = (size: number): number[] => Array.from({ length: Math.ceil(size / PART) }, (_, at) => at)
const isEmptied = (cause: unknown): boolean => isRecord(Object(cause)) && Object(cause).code === 'emptied'

function chunks<T>(list: readonly T[]): T[][] {
  return Array.from({ length: Math.ceil(list.length / AT_ONCE) }, (_, at) => list.slice(at * AT_ONCE, (at + 1) * AT_ONCE))
}

function namesIn(bytes: Uint8Array | undefined): string[] {
  const names: unknown = bytes ? JSON.parse(new TextDecoder().decode(bytes)) : []
  return Array.isArray(names) ? names.filter((name) => typeof name === 'string') : []
}

function joined(parts: readonly (Uint8Array | undefined)[], size: number): Uint8Array | null {
  const whole = new Uint8Array(size)
  let at = 0
  for (const part of parts) {
    if (!part || at + part.length > size) return null
    whole.set(part, at)
    at += part.length
  }
  return at === size ? whole : null
}

export class Pantry {
  private readonly store: Shelf
  private readonly project: string
  private readonly near = new Map<string, Uint8Array>()
  private isOpen = true

  constructor(store: Shelf, project: string) {
    this.store = store
    this.project = project
  }

  async take(marks: Marks): Promise<Stock> {
    const near = [...this.near].filter(([name]) => marks.has(name))
    if (near.length > 0 || !this.isOpen) return near
    try {
      return await this.kept(marks)
    } catch (cause) {
      if (isEmptied(cause)) await this.store.clear().catch(() => (this.isOpen = false))
      else this.isOpen = false
      return []
    }
  }

  private async kept(marks: Marks): Promise<Stock> {
    const [own, last] = await this.store.get([listOf(this.project), LAST])
    const parts = namesIn(own ?? last).flatMap((name) => {
      const known = marks.get(name)
      return known ? partsOf(known.size).map((at) => ({ name, key: `${FILES}${name}.${known.mark}/${at}` })) : []
    })
    const found = new Map<string, (Uint8Array | undefined)[]>()
    for (const some of chunks(parts)) {
      const values = await this.store.get(some.map(({ key }) => key))
      some.forEach(({ name }, at) => found.set(name, [...(found.get(name) ?? []), values[at]]))
    }
    return [...found].flatMap(([name, values]): Stock => {
      const whole = joined(values, marks.get(name)?.size ?? 0)
      return whole ? [[name, whole]] : []
    })
  }

  async keep(marks: Marks, used: readonly string[], fresh: Stock): Promise<void> {
    if (!this.isOpen) {
      for (const [name, bytes] of fresh) this.near.set(name, bytes)
      return
    }
    try {
      await this.store.lock('files', () => this.put(marks, used, fresh))
    } catch (cause) {
      this.isOpen = isEmptied(cause)
      for (const [name, bytes] of fresh) this.near.set(name, bytes)
    }
  }

  private async put(marks: Marks, used: readonly string[], fresh: Stock): Promise<void> {
    const there = new Set(await this.store.keys(FILES))
    const isWanted = (key: string): boolean => {
      const [, name = '', mark = ''] = /^file\/(.+)\.([0-9a-f]+)\/\d+$/.exec(key) ?? []
      return marks.get(name)?.mark === mark
    }
    const old = [...there].filter((key) => !isWanted(key))
    if (old.length > 0) await this.store.change({ delete: old })
    const parts = fresh.flatMap(([name, bytes]) =>
      partsOf(bytes.length).map((at): [string, Uint8Array] => [`${FILES}${name}.${marks.get(name)?.mark}/${at}`, bytes.slice(at * PART, (at + 1) * PART)]),
    )
    for (const some of chunks(parts.filter(([key]) => !there.has(key)))) await this.store.change({ put: new Map(some) })
    const list = new TextEncoder().encode(JSON.stringify(used))
    await this.store.change({ put: { [listOf(this.project)]: list, [LAST]: list } })
  }
}
