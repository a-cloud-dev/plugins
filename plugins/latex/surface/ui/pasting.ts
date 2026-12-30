import { ChangeSet } from '@codemirror/state'
import type { EditorView } from '@codemirror/view'
import { text } from '../core/fields.ts'
import { mayWrite, type Entry } from '../core/given.ts'
import { said } from '../core/words.ts'
import { insteadOnOwnLine, ownLine, pictureWords } from '../editor/inserting.ts'
import { hold, move, spots } from '../editor/spots.ts'
import { proseIn } from '../editor/prose.ts'
import { isInTabular, isTextAt, rowsWords, tableIn, tabularWords } from '../editor/tabular.ts'
import type { Around } from './around.ts'
import { needs } from './needing.ts'
import { folderOf, joinedPath } from './tree.ts'

const PICTURE = /\.(png|jpe?g|pdf|eps)$/i
const ENDINGS: Record<string, string> = { 'image/png': 'png', 'image/jpeg': 'jpg' }

export function pastedIn(data: DataTransfer | null, now: Date): File[] {
  if (!data || data.getData('text/plain') !== '') return []
  const stamp = now.toISOString().slice(0, 19).replace(/[T:]/g, '-')
  return [...data.files].flatMap((file, at) => {
    const ending = ENDINGS[file.type]
    return ending ? [new File([file], `picture-${stamp}${at > 0 ? `-${at + 1}` : ''}.${ending}`, { type: file.type })] : []
  })
}

export function pasteProse(around: Pick<Around, 'work' | 'tell'>, view: EditorView, path: string, html: string): boolean {
  if (view.state.readOnly || !/\.(tex|ltx)$/i.test(path)) return false
  const { from, to } = view.state.selection.main
  const before = view.state.sliceDoc(0, from)
  const words = isTextAt(before) && !isInTabular(before) ? proseIn(html) : null
  if (words === null) return false
  if (/\n|^\\(?:section|subsection|subsubsection|paragraph)\{/.test(words)) insteadOnOwnLine(view, `${words}\n`)
  else view.dispatch({ changes: { from, to, insert: words }, selection: { anchor: from + words.length }, scrollIntoView: true, userEvent: 'input.paste' })
  if (words.includes('\\href{')) needs(around, 'hyperref')
  return true
}

export function pasteTable(view: EditorView, path: string, html: string): boolean {
  if (view.state.readOnly || !/\.(tex|ltx)$/i.test(path)) return false
  const { from, to } = view.state.selection.main
  const before = view.state.sliceDoc(0, from)
  const rows = isTextAt(before) || isInTabular(before) ? tableIn(html) : null
  if (!rows) return false
  if (isInTabular(before)) {
    const insert = rowsWords(rows)
    view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + insert.length }, scrollIntoView: true, userEvent: 'input.paste' })
  } else insteadOnOwnLine(view, `${tabularWords(rows)}\n`)
  return true
}

export function droppedIn(data: DataTransfer | null): File[] {
  const files = [...(data?.files ?? [])]
  return files.every(({ name }) => PICTURE.test(name)) ? files : []
}

export function placeFor(name: string, entries: readonly Entry[]): string {
  const beside = entries.find(({ kind, path }) => (kind === 'file' || kind === 'linked') && PICTURE.test(path))
  const folder = beside ? folderOf(beside) : 'figures'
  const dot = name.lastIndexOf('.')
  const plain = name.slice(0, dot).normalize('NFKD').replace(/\p{M}/gu, '').replace(/[^\w-]+/g, '-').replace(/^-+|-+$/g, '') || 'picture'
  const known = new Set(entries.map(({ path }) => path.toLowerCase()))
  for (let number = 1; ; number += 1) {
    const path = joinedPath(folder, `${plain}${number > 1 ? `-${number}` : ''}${name.slice(dot).toLowerCase()}`)
    if (!known.has(path.toLowerCase())) return path
  }
}

export class Pasting {
  private readonly around: Pick<Around, 'work' | 'tell'>

  constructor(around: Pick<Around, 'work' | 'tell'>) {
    this.around = around
  }

  take(files: readonly File[]): boolean {
    const { work, tell } = this.around
    if (files.length === 0) return false
    if (!mayWrite(work.seen.get())) {
      tell(said(['Only somebody who may write can put pictures into this project.', 'Bilder in dieses Projekt legen darf nur, wer schreiben darf.'], work.surface.theme.locale))
      return true
    }
    void this.bring(files)
    return true
  }

  async bring(files: readonly File[]): Promise<void> {
    const { work, tell } = this.around
    const { active, entries } = work.seen.get()
    const spot = active === null ? null : hold(work, active)
    for (const file of files) {
      const path = placeFor(file.name, entries)
      const at = path.lastIndexOf('/')
      const upload = await work.surface.upload(path.slice(at + 1), file).catch(() => null)
      if (upload === null) tell(said([`${file.name} could not be sent. Try again.`, `${file.name} ließ sich nicht übertragen. Versuch es noch einmal.`], work.surface.theme.locale))
      else {
        const { done, data } = await work.asking.ask('picture', { folder: path.slice(0, Math.max(0, at)), upload })
        if (done && active !== null) this.insert(active, text(data), spot)
      }
    }
    if (active !== null && spot) move(work, active, spot, null)
  }

  private insert(file: string, path: string, spot: string | null): void {
    const { work } = this.around
    const state = work.written(file)
    if (!state || path === '') return
    const { head } = state.selection.main
    const at = spot === null ? head : (state.field(spots, false)?.get(spot) ?? head)
    const change = ownLine(state.doc, at, `${pictureWords(path, '0.7', '')}\n`)
    work.type(file, ChangeSet.of(change, state.doc.length))
    const now = work.written(file)
    const end = change.from + change.insert.length
    if (now && head === at && now.selection.main.head === head) work.put(file, now, { selection: { anchor: end }, scrollIntoView: true })
    if (spot !== null) move(work, file, spot, end)
    needs(this.around, 'graphicx')
  }
}
