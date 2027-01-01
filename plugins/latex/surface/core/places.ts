import { MapMode, type ChangeSet, type Text } from '@codemirror/state'
import { MOST_QUOTE, placeOf, quoteOf, type Remark, type Span } from './remarks.ts'

type Place = Span & { file: string; quote: string; put: string; isSure: boolean; told: string }

const onlyOne = (words: string, quote: string): number => {
  const at = words.indexOf(quote)
  return at >= 0 && words.indexOf(quote, at + 1) < 0 ? at : -1
}

const isLong = (quote: string): boolean => Array.from(quote).length >= MOST_QUOTE

const toldAt = ({ from, to }: Span): string => `${from}.${to}`

function isSureAt(doc: Text, { quote, from, to }: Remark, place: Span): boolean {
  if (quote === '') return from === to && place.from === from && doc.lineAt(place.from).text.trim() === ''
  if (place.from === from && place.to === to) return true
  return !isLong(quote) && onlyOne(doc.toString(), quote) >= 0
}

function follow(place: Place, changes: ChangeSet): Place {
  const { from, to, quote } = place
  if (from > changes.length || to > changes.length) return { ...place, isSure: false }
  if (quote === '' && from === to) {
    const at = changes.mapPos(from, 1, MapMode.TrackDel)
    const next = at ?? changes.mapPos(from, 1)
    return { ...place, from: next, to: next, isSure: place.isSure && at !== null }
  }
  let found: Span | null = null
  let isInside = false
  changes.iterChanges((start, end, begin, _finish, inserted) => {
    if (start > to || end < from) return
    if (start < to && end > from) isInside = true
    const at = onlyOne(inserted.toString(), quote)
    if (at >= 0 && (start <= from && end >= to)) found = { from: begin + at, to: begin + at + quote.length }
  })
  if (isInside && isLong(quote)) return { ...place, ...mapped(place, changes), isSure: false }
  return { ...place, ...(from === to || isInside ? (found ?? mapped(place, changes)) : mapped(place, changes)) }
}

function mapped({ from, to }: Span, changes: ChangeSet): Span {
  const start = changes.mapPos(from, 1)
  return { from: start, to: Math.max(start, changes.mapPos(to, -1)) }
}

export class Places {
  private readonly held = new Map<string, Place>()

  see(remarks: readonly Remark[], text: (file: string) => Text | undefined): void {
    for (const one of remarks) if (one.parent === null) this.fix(one, text(one.entry))
  }

  private fix(remark: Remark, doc: Text | undefined): Place | undefined {
    const { id, entry: file, quote, put } = remark
    const told = toldAt(remark)
    const held = this.held.get(id)
    const before = held?.file === file && held.quote === quote && held.put === put ? held : undefined
    if (before && (before.isSure || before.told === told)) return before
    const place = doc && placeOf(doc, remark)
    if (!doc || !place) return before
    const made = { ...place, file, quote, put, isSure: isSureAt(doc, remark, place), told }
    this.held.set(id, made)
    return made
  }

  of(remark: Remark, doc: Text): Span | null {
    const place = this.fix(remark, doc)
    return place ? { from: place.from, to: place.to } : null
  }

  sure(remark: Remark, doc: Text): Span | null {
    const place = this.fix(remark, doc)
    if (!place?.isSure || quoteOf(doc, place.from, place.to) !== remark.quote) return null
    return { from: place.from, to: place.to }
  }

  put(remark: Remark, { from, to }: Span): void {
    const { id, entry: file, quote, put } = remark
    this.held.set(id, { file, quote, put, from, to, isSure: true, told: toldAt(remark) })
  }

  forget(id: string): void {
    this.held.delete(id)
  }

  moved(file: string, changes: ChangeSet): void {
    for (const [id, place] of this.held) if (place.file === file) this.held.set(id, follow(place, changes))
  }
}
