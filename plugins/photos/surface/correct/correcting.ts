import { nameOf } from '../timeline/whole.ts'
import type { Area, Cell } from '../timeline/types.ts'
import { panelOf, type Panel } from './panel.ts'
import { isMoving, written, type Change } from './writing.ts'

type Open = { cell: Cell; bytes: Uint8Array<ArrayBuffer>; picture: ImageBitmap; panel: Panel }
type Before = { id: number; version: string; name: string; blob: Blob }

export type Correcting = { open: (cell: Cell) => void; close: () => void; isOpen: () => boolean; can: (cell: Cell) => boolean; done: (type: string, data: unknown) => void }

const versionIn = (data: unknown) => (typeof data === 'object' && data !== null && 'version' in data && typeof data.version === 'string' ? data.version : undefined)

export function correctingOf(surface: Area, root: HTMLElement, onShut: () => void): Correcting {
  let opened: Open | undefined
  let loading: number | undefined
  let sent: Omit<Before, 'version'> | undefined
  let before: Before | undefined

  const cover = (isCovered: boolean) => {
    for (const child of root.children) if (child !== opened?.panel.root) child.toggleAttribute('inert', isCovered)
  }
  const close = () => {
    loading = undefined
    if (!opened) return
    opened.panel.root.remove()
    opened.picture.close()
    opened = undefined
    cover(false)
    onShut()
  }
  const send = async (id: number, version: string, name: string, blob: Blob, isBack: boolean) => {
    surface.send('correct', { id, version, isBack, file: await surface.upload(name, blob) })
  }
  const save = async (change: Change) => {
    if (!opened) return
    const { cell, bytes, picture, panel } = opened
    panel.wait(true)
    try {
      const blob = await written(bytes, cell.media, picture, change)
      sent = { id: cell.id, name: cell.name, blob: new Blob([bytes], { type: cell.media }) }
      await send(cell.id, cell.version, cell.name, blob, false)
    } catch {
      panel.wait(false)
      surface.send('failed')
    }
  }
  const load = async (cell: Cell) => {
    loading = cell.id
    const bytes = new Uint8Array(await surface.read(nameOf(cell)))
    if (isMoving(cell.media, bytes)) return surface.send('moving')
    const picture = await createImageBitmap(new Blob([bytes], { type: cell.media }))
    if (loading !== cell.id) return picture.close()
    const panel = panelOf({ picture, words: surface.data.words, onSave: (change) => void save(change), onClose: close })
    opened = { cell, bytes, picture, panel }
    root.append(panel.root)
    cover(true)
    panel.focus()
  }
  const back = async () => {
    const old = before
    before = undefined
    if (!old) return surface.send('failed')
    await send(old.id, old.version, old.name, old.blob, true).catch(() => surface.send('failed'))
  }

  return {
    close,
    isOpen: () => opened !== undefined,
    can: ({ id }) => surface.data.correctable.includes(id) && surface.files.includes(nameOf({ id })),
    open: (cell) => {
      if (!opened) void load(cell).catch(() => surface.send('failed'))
    },
    done: (type, data) => {
      if (type === 'back') return void back()
      if (type === 'uncorrected') return opened?.panel.wait(false)
      const version = versionIn(data)
      before = sent && version !== undefined ? { ...sent, version } : undefined
      sent = undefined
      close()
    },
  }
}
