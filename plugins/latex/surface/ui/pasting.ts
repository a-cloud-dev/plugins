import { mayWrite, type Entry } from '../core/given.ts'
import { said } from '../core/words.ts'
import { onOwnLine, pictureWords } from '../editor/inserting.ts'
import type { Around } from './around.ts'
import type { Filing } from './filing.ts'
import { needs } from './needing.ts'
import { folderOf, joinedPath } from './tree.ts'

const PICTURE = /\.(png|jpe?g|pdf|eps)$/i
const LONGEST_MS = 60_000
const ENDINGS: Record<string, string> = { 'image/png': 'png', 'image/jpeg': 'jpg' }

export function pastedIn(data: DataTransfer | null, now: Date): File[] {
  if (!data || data.getData('text/plain') !== '') return []
  const stamp = now.toISOString().slice(0, 19).replace(/[T:]/g, '-')
  return [...data.files].flatMap((file, at) => {
    const ending = ENDINGS[file.type]
    return ending ? [new File([file], `picture-${stamp}${at > 0 ? `-${at + 1}` : ''}.${ending}`, { type: file.type })] : []
  })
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
  private readonly around: Around
  private readonly filing: Filing

  constructor(around: Around, filing: Filing) {
    this.around = around
    this.filing = filing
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

  private async bring(files: readonly File[]): Promise<void> {
    const { work } = this.around
    const { active, entries } = work.seen.get()
    const known = [...entries]
    for (const file of files) {
      const path = placeFor(file.name, known)
      known.push({ id: '', path, kind: 'file', size: 0, blob: null, linked: null })
      const at = path.lastIndexOf('/')
      const isThere = this.arrived(path)
      await this.filing.bring([new File([file], path.slice(at + 1), { type: file.type })], path.slice(0, Math.max(0, at)))
      if ((await isThere) && work.seen.get().active === active) this.insert(path)
    }
  }

  private arrived(path: string): Promise<boolean> {
    const { seen } = this.around.work
    return new Promise((resolve) => {
      const end = (isThere: boolean) => (leave(), clearTimeout(timer), resolve(isThere))
      const leave = seen.subscribe(() => seen.get().entries.some((entry) => entry.path === path) && end(true))
      const timer = setTimeout(() => end(false), LONGEST_MS)
    })
  }

  private insert(path: string): void {
    const { work } = this.around
    if (!work.editor || work.editor.state.readOnly) return
    onOwnLine(work.editor, `${pictureWords(path, '0.7', '')}\n`)
    needs(this.around, 'graphicx')
  }
}
