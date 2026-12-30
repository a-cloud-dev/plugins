import { opened, things as read } from '../file/read.ts'
import type { Added, Pictures, Refusal } from '../file/pictures.ts'
import { isPicture } from '../file/pictures.ts'
import { elements } from '../file/write.ts'
import { isRecord, linkOf, parsed } from '../model/check.ts'
import { united, type Point } from '../model/geometry.ts'
import type { Measure } from '../model/layout.ts'
import { LONGEST_TEXT, PLAIN, freshId, round, type Thing } from '../model/thing.ts'
import { reading } from '../model/arrange.ts'
import { copies, type Editor } from './editor.ts'
import { made } from './style.ts'

const MARK = 'data-board-things'
const MOST_PASTED = 5000
const WIDEST = 600

type Told = { readonly refused: (why: Refusal | 'much') => void; readonly board: (text: string) => void }

const escaped = (text: string): string => text.replace(/[&<>"]/g, (letter) => `&#${letter.charCodeAt(0)};`)

function heldIn(html: string): unknown {
  const holder = new DOMParser().parseFromString(html, 'text/html').querySelector(`[${MARK}]`)
  return holder ? parsed(holder.getAttribute(MARK) ?? '') : null
}

export function pasted(plain: string, html: string): readonly Thing[] | null {
  const held = html.includes(MARK) ? heldIn(html) : plain.startsWith('{"type":"excalidraw') ? parsed(plain) : null
  return isRecord(held) && Array.isArray(held.elements) ? read(held.elements) : null
}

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
    const body = JSON.stringify({ type: 'excalidraw/clipboard', elements: elements(things, this.measure) })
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
    if (held) return this.put(held)
    if (plain.trim() !== '') this.words(plain)
  }

  put(held: readonly Thing[], at: Point | null = this.at): void {
    if (held.length > MOST_PASTED) return this.told.refused('much')
    const box = united(held.map((thing) => this.editor.stage.bounds(thing)))
    const middle = at ?? this.editor.middle()
    const here = copies(held, round(middle.x - box.x - box.w / 2), round(middle.y - box.y - box.h / 2))
    const known = new Set(here.map(({ id }) => id))
    this.editor.add(here.map((thing) => ({ ...thing, frame: thing.frame !== null && known.has(thing.frame) ? thing.frame : null, start: thing.start && known.has(thing.start.id) ? thing.start : null, end: thing.end && known.has(thing.end.id) ? thing.end : null })))
  }

  private words(plain: string): void {
    const { x, y } = this.at ?? this.editor.middle()
    const text = plain.replaceAll('\r\n', '\n').trim().slice(0, LONGEST_TEXT)
    const isLong = text.split('\n').some((line) => this.measure(line, 20, false) > WIDEST)
    const link = linkOf(text)
    const thing = made('text', this.editor.state.looks.text, { id: freshId(), x: round(x), y: round(y), size: 20, by: this.editor.me, link, fixed: isLong, w: isLong ? WIDEST : 1 })
    this.editor.add([thing])
    this.editor.patch([[thing.id, { text }]], true)
  }

  async files(files: readonly File[], at: Point): Promise<void> {
    const boards = files.filter(({ name }) => /\.excalidraw$/i.test(name))
    for (const board of boards) this.told.board(await board.text())
    const added: Added[] = []
    for (const file of files.filter((one) => !boards.includes(one))) {
      const result = isPicture(file) ? await this.pictures.add(file) : 'kind'
      if (typeof result === 'string') this.told.refused(result)
      else added.push(result)
    }
    this.show(added, at)
  }

  show(added: readonly Added[], at: Point): void {
    let x = at.x
    const things = added.map(({ key, w, h }): Thing => {
      const scale = Math.min(1, WIDEST / Math.max(w, h))
      const thing = { ...PLAIN, id: freshId(), kind: 'picture' as const, picture: key, by: this.editor.me, x: round(x - (added.length === 1 ? (w * scale) / 2 : 0)), y: round(at.y - (h * scale) / 2), w: round(w * scale), h: round(h * scale) }
      x += w * scale + 24
      return thing
    })
    if (things.length > 0) this.editor.add(things)
  }

  async board(text: string, at: Point | null = null): Promise<void> {
    try {
      const { things, pictures } = opened(text)
      const keys = new Map<string, string>()
      for (const [key, url] of pictures) {
        if (!things.some(({ picture }) => picture === key)) continue
        const result = await this.pictures.add(blobOf(url))
        if (typeof result === 'string') this.told.refused(result)
        else keys.set(key, result.key)
      }
      this.put(things.map((thing) => (thing.picture === null ? thing : { ...thing, picture: keys.get(thing.picture) ?? null })), at)
    } catch {
      this.told.refused('kind')
    }
  }
}

function blobOf(url: string): Blob {
  const comma = url.indexOf(',')
  const bytes = Uint8Array.from(atob(url.slice(comma + 1)), (letter) => letter.charCodeAt(0))
  return new Blob([bytes], { type: url.slice(5, url.indexOf(';')) })
}
