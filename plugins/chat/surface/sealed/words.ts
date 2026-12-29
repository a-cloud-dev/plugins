import { Part, wordsOf, type Place } from './part.ts'
import type { DeviceStore } from './store.ts'

export type Told = Place & { text: string }
export type Reach = { room: string; position: number; at: number; complete: boolean }

type Head = { parts: number; reaches: Reach[] }

const HEAD = 'words/head'
const FULL = 5_000

const nameOf = (number: number) => `words/${number}`

export function isIn(text: string, query: string): boolean {
  const words = wordsOf(text)
  return wordsOf(query).every((start) => words.some((word) => word.startsWith(start)))
}

export class WordIndex {
  private readonly changed = new Set<number>()

  private constructor(
    private readonly store: DeviceStore,
    private readonly parts: Part[],
    private readonly reaches: Map<string, Reach>,
    private readonly full: number,
  ) {}

  static async open(store: DeviceStore, full = FULL): Promise<WordIndex> {
    const empty = () => new WordIndex(store, [], new Map(), full)
    const kept = await store.get(HEAD)
    if (!kept) return empty()
    try {
      const head = JSON.parse(new TextDecoder().decode(kept)) as Head
      const parts: Part[] = []
      for (let number = 0; number < head.parts; number += 1) {
        const bytes = await store.get(nameOf(number))
        if (!bytes) return empty()
        parts.push(await Part.opened(bytes))
      }
      return new WordIndex(store, parts, new Map(head.reaches.map((reach) => [reach.room, reach])), full)
    } catch {
      return empty()
    }
  }

  add(told: Told[]): void {
    for (const { text, ...place } of told) {
      this.forget(place)
      const last = this.parts.at(-1)
      const part = last && last.size < this.full ? last : new Part()
      if (part !== last) this.parts.push(part)
      part.add(place, text)
      this.changed.add(this.parts.length - 1)
    }
  }

  forget(place: Pick<Place, 'room' | 'position'>): void {
    this.parts.forEach((part, number) => {
      if (part.forget(place)) this.changed.add(number)
    })
  }

  find(query: string, room?: string): Place[] {
    const words = wordsOf(query)
    if (words.length === 0) return []
    return this.parts.flatMap((part) => part.find(words, room)).sort((one, other) => other.at - one.at || other.position - one.position)
  }

  reached(reach: Reach): void {
    this.reaches.set(reach.room, reach)
  }

  reachOf(room: string): Reach | undefined {
    return this.reaches.get(room)
  }

  completeSince(rooms: string[]): number | null | undefined {
    let since: number | undefined
    for (const room of rooms) {
      const reach = this.reaches.get(room)
      if (!reach) return null
      if (!reach.complete) since = Math.max(since ?? 0, reach.at)
    }
    return since
  }

  async save(): Promise<void> {
    const numbers = [...this.changed]
    this.changed.clear()
    const put: Record<string, Uint8Array> = {}
    for (const number of numbers) put[nameOf(number)] = await this.parts[number]!.packed()
    const head: Head = { parts: this.parts.length, reaches: [...this.reaches.values()] }
    put[HEAD] = new TextEncoder().encode(JSON.stringify(head))
    try {
      await this.store.change({ put })
    } catch (error) {
      for (const number of numbers) this.changed.add(number)
      throw error
    }
  }
}
