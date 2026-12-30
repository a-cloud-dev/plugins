import { unzipSync } from 'fflate'
import { isRecord, text } from '../core/fields.ts'
import { mayWrite, type Entry } from '../core/given.ts'
import { said, type Words } from '../core/words.ts'
import type { Around } from './around.ts'
import { put } from './converting.ts'
import { nameOf } from './tree.ts'
import { read } from './zipping.ts'

type Desk = Pick<Around, 'work' | 'tell'> & { runner?: Pick<Around['runner'], 'soon'> }
type Waiting = { order: number; path: string }

const LARGEST = 200 * 1024 * 1024

export const isPacked = (path: string): boolean => /\.zip$/i.test(path)

const waitingIn = (data: unknown): Waiting[] => (Array.isArray(data) ? data : []).flatMap((one) => (isRecord(one) && typeof one.order === 'number' ? [{ order: one.order, path: text(one.path) }] : []))

function taken(packed: Uint8Array, wanted: number): Uint8Array<ArrayBuffer> | null {
  let at = 0
  const found = Object.values(unzipSync(packed, { filter: ({ originalSize }) => at++ === wanted && originalSize <= LARGEST }))[0]
  return found ? new Uint8Array(found) : null
}

async function isPut(work: Desk['work'], packed: Uint8Array, order: number, path: string): Promise<boolean> {
  try {
    const bytes = taken(packed, order)
    if (bytes) await put(work, path, new Blob([bytes]))
    return bytes !== null
  } catch {
    return false
  }
}

const counted = (count: number): Words => (count === 1 ? ['One file', 'Eine Datei'] : [`${count} files`, `${count} Dateien`])

function saidAfter(name: string, came: number, failed: string[]): Words {
  const [en, de] = counted(came)
  if (failed.length === 0) return [`${en} came out of ${name}.`, `${de} aus ${name} ${came === 1 ? 'ist' : 'sind'} da.`]
  const paths = failed.slice(0, 5).join(', ') + (failed.length > 5 ? ' …' : '')
  return [`${en} came out of ${name}. Not taken: ${paths}. ${name} stays, so you can try again.`, `${de} aus ${name} ${came === 1 ? 'ist' : 'sind'} da. Nicht übernommen: ${paths}. ${name} bleibt, damit du es noch einmal versuchen kannst.`]
}

export async function unpack({ work, tell, runner }: Desk, given: Entry, isAsked: boolean): Promise<void> {
  const say = (words: Words) => tell(said(words, work.surface.theme.locale))
  const name = nameOf(given.path)
  try {
    const { done, data } = await work.asking.ask('unpack', { id: given.id })
    if (!done || !given.blob) return
    const waiting = waitingIn(data)
    if (waiting.length === 0 && isAsked) say([`Everything in ${name} is here already.`, `Alles aus ${name} ist schon da.`])
    if (waiting.length > 0) {
      const [en, de] = counted(waiting.length)
      say([`${en} of ${name} are being unpacked. Leave this page open.`, `${de} aus ${name} werden entpackt. Lass diese Seite offen.`])
    }
    const packed = waiting.length > 0 ? await read(work, given.blob) : new Uint8Array()
    const failed: string[] = []
    for (const { order, path } of waiting) {
      if (!(await isPut(work, packed, order, path))) failed.push(path)
    }
    await work.asking.ask('unpacked', { id: given.id, away: !isAsked && failed.length === 0 })
    if (waiting.length > 0) say(saidAfter(name, waiting.length - failed.length, failed))
    runner?.soon()
  } catch {
    say([`${name} could not be unpacked. Try again.`, `${name} ließ sich nicht entpacken. Versuch es noch einmal.`])
  }
}

export async function unpackFirst(desk: Desk, id: string): Promise<void> {
  const seen = desk.work.seen.get()
  const entry = seen.entries.find((one) => one.id === id && isPacked(one.path))
  if (entry && mayWrite(seen)) await unpack(desk, entry, false)
}
