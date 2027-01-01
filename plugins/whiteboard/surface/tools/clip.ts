import { opened, picturesOf, things as read } from '../file/read.ts'
import type { Added, Pictures, Refusal } from '../file/pictures.ts'
import { isPicture } from '../file/pictures.ts'
import { elements } from '../file/write.ts'
import { isRecord, opensOf, parsed } from '../model/check.ts'
import type { Point, Rect } from '../model/geometry.ts'
import { freePlace } from '../model/place.ts'
import type { Measure } from '../model/layout.ts'
import { LONGEST_TEXT, PLAIN, freshId, round, type Thing } from '../model/thing.ts'
import { reading } from '../model/arrange.ts'
import { copies, type Editor } from './editor.ts'
import { made } from './style.ts'

const MARK = 'data-board-things'
const MOST_PASTED = 5000
const WIDEST = 600
const GAP = 24
const APART = 60
const MOST_CARRIED = 8_000_000

type Told = { readonly refused: (why: Refusal | 'much' | 'heavy') => void }
type Held = { readonly things: readonly Thing[]; readonly pictures: ReadonlyMap<string, string> }

const escaped = (text: string): string => text.replace(/[&<>"]/g, (letter) => `&#${letter.charCodeAt(0)};`)

function heldIn(html: string): unknown {
  const holder = new DOMParser().parseFromString(html, 'text/html').querySelector(`[${MARK}]`)
  return holder ? parsed(holder.getAttribute(MARK) ?? '') : null
}

export function pasted(plain: string, html: string): Held | null {
  const held = html.includes(MARK) ? heldIn(html) : plain.startsWith('{"type":"excalidraw') ? parsed(plain) : null
  return isRecord(held) && Array.isArray(held.elements) ? { things: read(held.elements), pictures: picturesOf(held.files) } : null
}

export const laidName = (nth: number): string => `laid${nth}`

export class Clip {
  private at: Point | null = null

  constructor(private editor: Editor, private pictures: Pictures, private measure: Measure, private told: Told) {}

  point(at: Point | null): void {
    this.at = at
  }

  copy(event: ClipboardEvent, isCut: boolean): void {
    const things = this.editor.withContents(this.editor.chosen)
    if (things.length === 0 || !event.clipboardData) return
    event.preventDefault()
    const body = JSON.stringify({ type: 'excalidraw/clipboard', elements: elements(things, this.measure), files: this.carried(things) })
    const words = reading(things).flatMap(({ text }) => (text === '' ? [] : [text])).join('\n')
    event.clipboardData.setData('text/plain', words === '' ? body : words)
    event.clipboardData.setData('text/html', `<div ${MARK}="${escaped(body)}">${escaped(words).replaceAll('\n', '<br>')}</div>`)
    if (isCut) this.editor.remove()
  }

  paste(event: ClipboardEvent): void {
    const { clipboardData } = event
    if (!clipboardData || !this.editor.state.writes) return
    event.preventDefault()
    const files = [...clipboardData.files]
    if (files.length > 0) return void this.files(files, this.at ?? this.editor.middle())
    const plain = clipboardData.getData('text/plain')
    const held = pasted(plain, clipboardData.getData('text/html'))
    if (held) return void this.bring(held)
    if (plain.trim() !== '') this.words(plain)
  }

  private carried(things: readonly Thing[]): Record<string, { dataURL: string }> {
    const urls = things.flatMap(({ picture }) => {
      const url = picture === null ? undefined : this.pictures.urls.get(picture)
      return picture === null || url === undefined ? [] : [[picture, { dataURL: url }] as const]
    })
    if (urls.reduce((sum, [, { dataURL }]) => sum + dataURL.length, 0) <= MOST_CARRIED) return Object.fromEntries(urls)
    this.told.refused('heavy')
    return {}
  }

  lay(held: readonly Thing[], isFirst = false): void {
    const mine = held.map((thing) => ({ ...thing, by: this.editor.me }))
    if (isFirst) this.put(mine, this.around(mine, this.editor.middle()), laidName)
    else this.put(mine, this.beside(this.around(mine, this.editor.middle()), false))
    this.editor.show(this.editor.chosen)
    this.editor.choose([])
  }

  private around(held: readonly Thing[], { x, y }: Point): Rect {
    const { w, h } = this.editor.rectOf(held)
    return { x: x - w / 2, y: y - h / 2, w, h }
  }

  private beside(box: Rect, mayBeInside: boolean): Point {
    const there = this.editor.board.all()
    const isRoom = ({ kind, locked }: Thing): boolean => mayBeInside && (kind === 'frame' || locked)
    const rectsOf = (things: readonly Thing[]): Rect[] => things.map((thing) => this.editor.stage.bounds(thing))
    return freePlace(box, rectsOf(there.filter((thing) => !isRoom(thing))), mayBeInside ? GAP : APART, rectsOf(there.filter(isRoom)))
  }

  private drop(held: readonly Thing[], at: Point): void {
    if (held.length > MOST_PASTED) return this.told.refused('much')
    const wanted = this.around(held, at)
    const spot = this.beside(wanted, !held.some(({ kind }) => kind === 'frame'))
    this.put(held, spot)
    if (spot.x !== wanted.x || spot.y !== wanted.y) this.editor.reveal(this.editor.chosen)
  }

  private put(held: readonly Thing[], to: Point, nameOf?: (nth: number) => string): void {
    const box = this.editor.rectOf(held)
    const here = copies(held, round(to.x - box.x), round(to.y - box.y), nameOf)
    const known = new Set(here.map(({ id }) => id))
    this.editor.add(here.map((thing) => ({ ...thing, frame: thing.frame !== null && known.has(thing.frame) ? thing.frame : null, start: thing.start && known.has(thing.start.id) ? thing.start : null, end: thing.end && known.has(thing.end.id) ? thing.end : null })))
  }

  private words(plain: string): void {
    const { x, y } = this.at ?? this.editor.middle()
    const text = plain.replaceAll('\r\n', '\n').trim().slice(0, LONGEST_TEXT)
    const isLong = text.split('\n').some((line) => this.measure(line, 20, false) > WIDEST)
    const link = opensOf(text)
    const thing = made('text', this.editor.state.looks.text, { id: freshId(), x: round(x), y: round(y), size: 20, by: this.editor.me, link, fixed: isLong, w: isLong ? WIDEST : 1 })
    this.editor.add([thing])
    this.editor.patch([[thing.id, { text }]], true)
  }

  async files(files: readonly File[], at: Point): Promise<void> {
    const boards = files.filter(({ name }) => /\.excalidraw$/i.test(name))
    for (const board of boards) await this.board(await board.text(), at)
    const added: Added[] = []
    for (const file of files.filter((one) => !boards.includes(one))) {
      const result = isPicture(file) ? await this.pictures.add(file) : 'kind'
      if (typeof result === 'string') this.told.refused(result)
      else added.push(result)
    }
    this.show(added, at)
  }

  show(added: readonly Added[], at: Point): void {
    const sized = added.map(({ key, w, h }) => ({ key, w: w * Math.min(1, WIDEST / Math.max(w, h)), h: h * Math.min(1, WIDEST / Math.max(w, h)) }))
    let x = at.x - sized.reduce((sum, { w }) => sum + w + GAP, -GAP) / 2
    const things = sized.map(({ key, w, h }): Thing => {
      const thing = { ...PLAIN, id: freshId(), kind: 'picture' as const, picture: key, by: this.editor.me, x: round(x), y: round(at.y - h / 2), w: round(w), h: round(h) }
      x += w + GAP
      return thing
    })
    if (things.length > 0) this.editor.add(things)
  }

  private async board(text: string, at: Point): Promise<void> {
    try {
      await this.bring(opened(text), at)
    } catch {
      this.told.refused('kind')
    }
  }

  private async bring({ things, pictures }: Held, at?: Point): Promise<void> {
    const keys = new Map<string, string>()
    const there = new Set(this.editor.board.all().flatMap(({ picture }) => picture ?? []))
    for (const key of new Set(things.flatMap(({ picture }) => picture ?? []))) {
      const url = pictures.get(key)
      if (this.pictures.urls.has(key) || there.has(key)) {
        keys.set(key, key)
        continue
      }
      const result = url === undefined ? 'sent' : await this.pictures.add(blobOf(url))
      if (typeof result === 'string') this.told.refused(result)
      else keys.set(key, result.key)
    }
    const arrived = things.filter(({ picture }) => picture === null || keys.has(picture))
    if (arrived.length > 0) this.drop(arrived.map((thing) => ({ ...thing, picture: thing.picture && (keys.get(thing.picture) ?? null) })), at ?? this.at ?? this.editor.middle())
  }
}

function blobOf(url: string): Blob {
  const comma = url.indexOf(',')
  const bytes = Uint8Array.from(atob(url.slice(comma + 1)), (letter) => letter.charCodeAt(0))
  return new Blob([bytes], { type: url.slice(5, url.indexOf(';')) })
}
