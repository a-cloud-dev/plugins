export type Place = { room: string; position: number; at: number }

type Kept = { rooms: string[]; places: [number, number, number][]; gone: number[] }

const WORD = /[\p{L}\p{N}]+/gu
const MARKS = /\p{M}+/gu

export function wordsOf(text: string): string[] {
  const plain = text.normalize('NFKD').replace(MARKS, '').replace(/ß/g, 'ss').toLowerCase()
  return [...new Set(plain.match(WORD) ?? [])]
}

export class Part {
  private readonly rooms: string[] = []
  private readonly places: [number, number, number][] = []
  private readonly gone = new Set<number>()
  private readonly known = new Map<string, number>()
  private readonly fresh = new Map<string, number[]>()
  private closed = '\n'
  private isStale = false

  get size(): number {
    return this.places.length
  }

  holds(place: Pick<Place, 'room' | 'position'>): boolean {
    return this.known.has(`${place.room} ${place.position}`)
  }

  add(place: Place, text: string): void {
    const number = this.places.length
    let room = this.rooms.indexOf(place.room)
    if (room < 0) room = this.rooms.push(place.room) - 1
    this.places.push([room, place.position, place.at])
    this.known.set(`${place.room} ${place.position}`, number)
    for (const word of wordsOf(text)) {
      const numbers = this.fresh.get(word)
      if (numbers) numbers.push(number)
      else this.fresh.set(word, [number])
    }
  }

  forget(place: Pick<Place, 'room' | 'position'>): boolean {
    const name = `${place.room} ${place.position}`
    const number = this.known.get(name)
    if (number === undefined) return false
    this.known.delete(name)
    this.gone.add(number)
    this.isStale = true
    return true
  }

  find(words: string[], room?: string): Place[] {
    const [first, ...others] = words.map((word) => this.numbers(word))
    if (!first) return []
    const found: Place[] = []
    for (const number of first) {
      if (this.gone.has(number) || !others.every((one) => one.has(number))) continue
      const [at, position, when] = this.places[number]!
      const name = this.rooms[at]!
      if (room === undefined || room === name) found.push({ room: name, position, at: when })
    }
    return found
  }

  private numbers(start: string): Set<number> {
    const hits = new Set<number>()
    for (const [word, numbers] of this.fresh) if (word.startsWith(start)) for (const number of numbers) hits.add(number)
    let line = this.closed.indexOf(`\n${start}`)
    while (line >= 0) {
      const tab = this.closed.indexOf('\t', line)
      const end = this.closed.indexOf('\n', line + 1)
      for (const number of numbersIn(this.closed.slice(tab + 1, end))) hits.add(number)
      line = this.closed.indexOf(`\n${start}`, end)
    }
    return hits
  }

  async packed(): Promise<Uint8Array> {
    this.close()
    const kept: Kept = { rooms: this.rooms, places: this.places, gone: [...this.gone] }
    return through(new TextEncoder().encode(JSON.stringify(kept) + this.closed), new CompressionStream('deflate-raw'))
  }

  static async opened(bytes: Uint8Array): Promise<Part> {
    const text = new TextDecoder().decode(await through(bytes, new DecompressionStream('deflate-raw')))
    const border = text.indexOf('\n')
    const kept = JSON.parse(text.slice(0, border)) as Kept
    const part = new Part()
    part.closed = text.slice(border)
    part.rooms.push(...kept.rooms)
    for (const place of kept.places) part.places.push(place)
    for (const number of kept.gone) part.gone.add(number)
    kept.places.forEach(([room, position], number) => {
      if (!part.gone.has(number)) part.known.set(`${kept.rooms[room]} ${position}`, number)
    })
    return part
  }

  private close(): void {
    if (this.fresh.size === 0 && !this.isStale) return
    const words = new Map(this.closed.split('\n').filter(Boolean).map((line): [string, number[]] => {
      const tab = line.indexOf('\t')
      return [line.slice(0, tab), numbersIn(line.slice(tab + 1))]
    }))
    for (const [word, numbers] of this.fresh) words.set(word, [...(words.get(word) ?? []), ...numbers])
    const lines = [...words].flatMap(([word, all]) => {
      const numbers = all.filter((number) => !this.gone.has(number))
      return numbers.length === 0 ? [] : [`${word}\t${numbers.map((number, at) => (number - (numbers[at - 1] ?? 0)).toString(36)).join(' ')}`]
    })
    this.fresh.clear()
    this.isStale = false
    this.closed = `\n${lines.map((line) => `${line}\n`).join('')}`
  }
}

function numbersIn(steps: string): number[] {
  let number = 0
  return steps.split(' ').map((step) => (number += parseInt(step, 36)))
}

async function through(bytes: Uint8Array, change: GenericTransformStream): Promise<Uint8Array> {
  const stream = new Blob([bytes as BlobPart]).stream().pipeThrough(change as ReadableWritablePair<Uint8Array, BufferSource>)
  return new Uint8Array(await new Response(stream).arrayBuffer())
}
