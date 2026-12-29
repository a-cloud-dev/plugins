import { closed } from './type1.ts'

export type Place = readonly [name: string, at: number, size: number]
export type Index = readonly Readonly<Record<string, readonly Place[]>>[]
export type Found = { kind: string; shelf: number; at: number; size: number }
export type Loading = (shelf: number) => Uint8Array

export class Shelves {
  private readonly places = new Map<string, Map<string, Found>>()
  private readonly open = new Map<number, Uint8Array>()
  private readonly files = new Map<string, Uint8Array>()
  private readonly load: Loading
  private readonly used = new Set<number>()

  constructor(index: Index, load: Loading) {
    this.load = load
    index.forEach((kinds, shelf) => {
      for (const [kind, list] of Object.entries(kinds)) {
        const names = this.places.get(kind) ?? new Map<string, Found>()
        for (const [name, at, size] of list) names.set(name, { kind, shelf, at, size })
        this.places.set(kind, names)
      }
    })
  }

  get kinds(): string[] {
    return [...this.places.keys()]
  }

  get opened(): readonly number[] {
    return [...this.used]
  }

  find(kind: string, name: string): Found | undefined {
    return this.places.get(kind)?.get(name)
  }

  names(kind: string): string[] {
    return [...(this.places.get(kind)?.keys() ?? [])]
  }

  put(shelf: number, bytes: Uint8Array): void {
    this.open.set(shelf, bytes)
  }

  read({ kind, shelf, at, size }: Found): Uint8Array {
    const name = `${shelf} ${at}`
    const known = this.files.get(name)
    if (known) return known
    this.used.add(shelf)
    const bytes = this.open.get(shelf) ?? this.load(shelf)
    this.open.set(shelf, bytes)
    const file = bytes.slice(at, at + size)
    const made = kind === 'type1' ? closed(file) : file
    this.files.set(name, made)
    return made
  }

  rest(): void {
    this.open.clear()
  }
}
