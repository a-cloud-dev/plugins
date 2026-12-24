export type Written = { seq: number; data: string }
export type Mark = { v: string; upto: number; whole?: boolean }
export type Entry = { seq: number } & ({ step: string } | { mark: Mark })

type Piece = { t: 'step'; id: string; i: number; n: number; text: string }
type Told = Piece | ({ t: 'file' } & Mark)

const PIECE = 20_000

export function piecesOf(id: string, text: string): string[] {
  const n = Math.max(1, Math.ceil(text.length / PIECE))
  return Array.from({ length: n }, (_, i) => JSON.stringify({ t: 'step', id, i, n, text: text.slice(i * PIECE, (i + 1) * PIECE) } satisfies Piece))
}

export const markText = (mark: Mark): string => JSON.stringify({ t: 'file', ...mark } satisfies Told)

function read(data: string): Told | null {
  try {
    const told = JSON.parse(data) as Told
    return told.t === 'step' || told.t === 'file' ? told : null
  } catch {
    return null
  }
}

export class Log {
  end = 0
  bytes = 0
  broken = false
  private entries: Entry[] = []
  private open: { id: string; parts: string[] } | null = null

  begin(version: number, data: string | null): void {
    if (version <= this.end) return
    const told = data === null ? null : read(data)
    this.broken = this.end > 0
    this.end = version
    this.open = null
    this.entries = told?.t === 'file' ? [{ seq: version, mark: { v: told.v, upto: told.upto, whole: told.whole === true } }] : []
  }

  take(ops: readonly Written[]): void {
    for (const { seq, data } of ops) {
      if (seq <= this.end) continue
      if (seq > this.end + 1) this.broken = true
      this.end = seq
      this.bytes += data.length
      this.note(seq, read(data))
    }
  }

  after(seq: number): readonly Entry[] {
    return this.entries.filter((entry) => entry.seq > seq)
  }

  marked(version: string): Mark | null {
    const marks = this.entries.flatMap((entry) => ('mark' in entry ? [{ seq: entry.seq, mark: entry.mark }] : []))
    const at = marks.findLastIndex(({ mark }) => mark.v === version)
    if (at < 0 || marks.slice(at + 1).some(({ mark }) => mark.whole)) return null
    return marks[at]?.mark ?? null
  }

  newest(): string | null {
    return this.entries.reduce<string | null>((found, entry) => ('mark' in entry ? entry.mark.v : found), null)
  }

  forget(upto: number): void {
    this.bytes = 0
    const last = this.entries.findLastIndex((entry) => 'mark' in entry && entry.mark.upto <= upto)
    this.entries = this.entries.filter((entry, at) => at >= last || entry.seq > upto)
  }

  private note(seq: number, told: Told | null): void {
    if (told?.t === 'file') this.entries.push({ seq, mark: { v: told.v, upto: told.upto, whole: told.whole === true } })
    if (told?.t !== 'step') return void (this.open = null)
    if (told.i === 0) this.open = { id: told.id, parts: [] }
    if (this.open?.id !== told.id || this.open.parts.length !== told.i) return void (this.open = null)
    this.open.parts.push(told.text)
    if (told.i < told.n - 1) return
    this.entries.push({ seq, step: this.open.parts.join('') })
    this.open = null
  }
}
