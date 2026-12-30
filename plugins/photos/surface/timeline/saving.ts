import { zipSync } from 'fflate'
import { make, type Area, type Cell } from './types.ts'

const MOST = 100
const MOST_BYTES = 400 * 1024 * 1024

export type Saving = { begin: (ids: readonly number[]) => void; arrived: () => void; wanted: () => readonly number[] }

type Wiring = { surface: Area; note: HTMLElement; nameOf: (id: number) => string; onWant: () => void }

export function nameApart(names: readonly string[]): string[] {
  const taken = new Set<string>()
  return names.map((name) => {
    const dot = name.lastIndexOf('.')
    const [stem, ending] = dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, '']
    let free = name
    for (let at = 2; taken.has(free.toLowerCase()); at += 1) free = `${stem} (${at})${ending}`
    taken.add(free.toLowerCase())
    return free
  })
}

export const namesOf = (cells: readonly Cell[]): ReadonlyMap<number, string> => new Map(cells.map(({ id, name }) => [id, name]))

export function savingOf({ surface, note, nameOf, onWant }: Wiring): Saving {
  let ids: readonly number[] = []
  let isPacking = false

  const say = (...inside: (Node | string)[]) => {
    note.replaceChildren(...inside)
    note.hidden = inside.length === 0
  }
  const end = () => {
    ids = []
    say()
    onWant()
  }
  const offer = (blob: Blob) => {
    const save = make('button', 'ac-button ac-filled', surface.data.words.download)
    save.type = 'button'
    save.addEventListener('click', () => {
      void surface.download(`${surface.data.words.archiveName}.zip`, blob).catch(() => surface.send('failed'))
      end()
    })
    say(surface.data.words.ready, save)
    save.focus()
  }
  const pack = async () => {
    isPacking = true
    const names = nameApart(ids.map(nameOf))
    const files: Record<string, Uint8Array> = {}
    let bytes = 0
    try {
      for (const [at, id] of ids.entries()) {
        const content = new Uint8Array(await surface.read(`whole.${id}`))
        bytes += content.byteLength
        if (bytes > MOST_BYTES) return say(surface.data.words.tooMany)
        files[names[at] ?? String(id)] = content
      }
      const zip = zipSync(files, { level: 0 })
      offer(new Blob([new Uint8Array(zip)], { type: 'application/zip' }))
    } catch {
      end()
      surface.send('failed')
    } finally {
      isPacking = false
    }
  }

  return {
    wanted: () => ids,
    begin: (chosen) => {
      if (chosen.length > MOST) return say(surface.data.words.tooMany)
      ids = chosen
      say(surface.data.words.preparing)
      onWant()
    },
    arrived: () => {
      const missing = ids.some((id) => !surface.files.includes(`whole.${id}`))
      if (ids.length > 0 && !isPacking && !missing) void pack()
    },
  }
}
