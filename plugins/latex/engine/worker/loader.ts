export const UNLOADED = 'unloaded'

export type Loaded = { loaded: number; total: number }
export type Marks = Readonly<Record<string, readonly [size: number, mark: string]>>
export type Stock = [string, Uint8Array][]

const EVERY = 100_000

export class Loader {
  private readonly place: (name: string) => string
  private known: Marks = {}
  private readonly stock = new Map<string, Uint8Array>()
  private readonly names = new Set<string>()
  private readonly fresh = new Map<string, Uint8Array>()
  private loaded = 0
  private total = 0
  private said = 0
  private tell: ((now: Loaded) => void) | null = null

  constructor(place: (name: string) => string) {
    this.place = place
  }

  get marks(): Marks {
    return this.known
  }

  knows(marks: Marks): void {
    this.known = marks
  }

  hold(stock: Stock): void {
    for (const [name, bytes] of stock) this.stock.set(name, bytes)
  }

  fetched(): { used: string[]; fresh: Stock } {
    const fresh = [...this.fresh]
    this.fresh.clear()
    return { used: [...this.names], fresh }
  }

  private held(name: string): Uint8Array | undefined {
    if (name in this.known) this.names.add(name)
    return this.stock.get(name)
  }

  private brought(name: string, bytes: Uint8Array): Uint8Array {
    if (name in this.known) this.fresh.set(name, bytes)
    if (/^\d+$/.test(name)) this.stock.set(name, bytes)
    return bytes
  }

  watch(tell: ((now: Loaded) => void) | null): void {
    this.tell = tell
    if (this.loaded < this.total) this.say()
  }

  private say(): void {
    this.said = this.loaded
    this.tell?.({ loaded: this.loaded, total: this.total })
  }

  private wants(name: string): number {
    const size = this.known[name]?.[0] ?? 0
    this.total += size
    return size
  }

  private has(bytes: number): void {
    this.loaded += bytes
    if (this.loaded >= this.total || this.loaded - this.said >= EVERY) this.say()
  }

  async get(name: string): Promise<Uint8Array> {
    const known = this.held(name)
    if (known) return known
    const size = this.wants(name)
    let held = 0
    const parts: Uint8Array<ArrayBuffer>[] = []
    try {
      const answer = await fetch(this.place(name))
      if (!answer.ok || !answer.body) throw new Error(UNLOADED)
      const reader = answer.body.getReader()
      for (let next = await reader.read(); !next.done; next = await reader.read()) {
        parts.push(next.value)
        held += next.value.length
        if (size > 0) this.has(next.value.length)
      }
      return this.brought(name, new Uint8Array(await new Blob(parts).arrayBuffer()))
    } catch {
      this.total -= size
      if (size > 0) this.loaded -= held
      throw new Error(UNLOADED)
    }
  }

  now(name: string): Uint8Array {
    const known = this.held(name)
    if (known) return known
    const size = this.wants(name)
    const asked = new XMLHttpRequest()
    asked.open('GET', this.place(name), false)
    asked.responseType = 'arraybuffer'
    try {
      asked.send()
    } catch {
      this.total -= size
      throw new Error(UNLOADED)
    }
    const { response } = asked
    if (asked.status !== 200 || !(response instanceof ArrayBuffer)) {
      this.total -= size
      throw new Error(UNLOADED)
    }
    this.has(size)
    return this.brought(name, new Uint8Array(response))
  }
}
