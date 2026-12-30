import type { Asked, Made } from '../foreign/asked.ts'
import { text } from '../core/fields.ts'
import { mayWrite, type Entry } from '../core/given.ts'
import { whole } from '../core/whole.ts'
import { said, type Words } from '../core/words.ts'
import type { Workspace } from '../core/workspace.ts'
import type { Around } from './around.ts'
import { needs } from './needing.ts'
import { joinedPath, nameOf } from './tree.ts'
import { read } from './zipping.ts'

export type Turn = (assets: string, asked: Asked) => Promise<Made | null>
type Desk = Pick<Around, 'work' | 'tell'> & { runner?: Pick<Around['runner'], 'soon'> }

const LONGEST_MS = 120_000

export const isWord = (path: string): boolean => /\.docx$/i.test(path)
export const isDocument = (path: string): boolean => isWord(path) || /\.(?:md|markdown)$/i.test(path)

export async function turnedByWorker(assets: string, asked: Asked): Promise<Made | null> {
  const code = await (await fetch(new URL('word.js', assets))).text()
  const address = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))
  const worker = new Worker(address)
  try {
    return await new Promise<Made | null>((resolve) => {
      setTimeout(() => resolve(null), LONGEST_MS)
      worker.onmessage = ({ data }: MessageEvent<Made | null>) => resolve(data)
      worker.onerror = () => resolve(null)
      worker.postMessage(asked, [asked.bytes.buffer])
    })
  } finally {
    worker.terminate()
    URL.revokeObjectURL(address)
  }
}

async function bytesOf(work: Workspace, given: File | Entry): Promise<Uint8Array<ArrayBuffer> | null> {
  if (given instanceof File) return new Uint8Array(await given.arrayBuffer())
  if (given.kind === 'text' && !(await whole(work))) return null
  if (given.kind === 'text') return new Uint8Array(new TextEncoder().encode(work.text(given.id)?.toString() ?? ''))
  return given.blob === null ? null : new Uint8Array(await read(work, given.blob))
}

function freeName(work: Workspace, folder: string, name: string): string {
  const plain = name.replace(/\.\w+$/, '').normalize('NFKD').replace(/\p{M}/gu, '').replace(/ß/g, 'ss').replace(/[^\w-]+/g, '-').replace(/^-+|-+$/g, '') || 'text'
  const known = new Set(work.seen.get().entries.map(({ path }) => path.toLowerCase()))
  for (let number = 1; ; number += 1) {
    const path = joinedPath(folder, `${plain}${number > 1 ? `-${number}` : ''}`)
    if (!known.has(`${path}.tex`.toLowerCase()) && !known.has(`${path}-pictures`.toLowerCase())) return path
  }
}

export async function put(work: Workspace, path: string, content: Blob): Promise<string> {
  const at = path.lastIndexOf('/')
  const upload = await work.surface.upload(path.slice(at + 1), content)
  const { done, data } = await work.asking.ask('picture', { folder: path.slice(0, Math.max(0, at)), upload })
  if (!done) throw new Error('refused')
  return text(data)
}

function saidAfter(path: string, isPart: boolean, lost: number): Words {
  const name = path.replace(/\.tex$/, '')
  const [en, de] = isPart ? [`${path} is ready. Write \\input{${name}} where it should stand.`, `${path} ist fertig. Schreib \\input{${name}} dorthin, wo es stehen soll.`] : [`${path} is ready.`, `${path} ist fertig.`]
  if (lost === 0) return [en, de]
  const some: Words = lost === 1 ? [' One picture is in a format LaTeX cannot show. Its place is marked.', ' Ein Bild hat ein Format, das LaTeX nicht zeigen kann. Seine Stelle ist markiert.'] : [` ${lost} pictures are in a format LaTeX cannot show. Their places are marked.`, ` ${lost} Bilder haben ein Format, das LaTeX nicht zeigen kann. Ihre Stellen sind markiert.`]
  return [en + some[0], de + some[1]]
}

export async function convert({ work, tell, runner }: Desk, given: File | Entry, folder: string, turn: Turn = turnedByWorker): Promise<void> {
  const say = (words: Words) => tell(said(words, work.surface.theme.locale))
  const name = given instanceof File ? given.name : nameOf(given.path)
  const failed: Words = [`${name} could not be turned into LaTeX.`, `${name} ließ sich nicht in LaTeX umwandeln.`]
  try {
    const bytes = await bytesOf(work, given)
    if (!bytes) return say(failed)
    const { main, entries } = work.seen.get()
    const isPart = work.at(main) !== undefined
    const wanted = freeName(work, folder, name)
    const made = await turn(work.surface.assets, { bytes, isWord: isWord(name), folder: `${wanted}-pictures`, isPart, language: work.surface.theme.locale, files: entries.map(({ path }) => path) })
    if (!made) return say(failed)
    let { words } = made
    for (const picture of made.pictures) {
      const asked = `${wanted}-pictures/${picture.name}`
      const path = await put(work, asked, new Blob([picture.bytes], { type: picture.type }))
      if (path !== asked) words = words.replaceAll(`{${asked}}`, `{${path}}`)
    }
    const path = await put(work, `${wanted}.tex`, new Blob([words], { type: 'text/plain' }))
    if (!isPart) {
      once(work, () => work.seen.get().main === path, () => runner?.soon())
      work.surface.send('main', path)
    }
    if (isPart) made.needs.forEach((one) => needs({ work, tell }, one))
    once(work, () => work.at(path) !== undefined, () => work.open(work.at(path)?.id ?? ''))
    say(saidAfter(path, isPart, made.lost))
  } catch {
    say([`${name} could not be brought in. Try again.`, `${name} ließ sich nicht übernehmen. Versuch es noch einmal.`])
  }
}

function once({ seen }: Workspace, isSo: () => boolean, then: () => void): void {
  if (isSo()) return then()
  const stop = seen.subscribe(() => {
    if (!isSo()) return
    stop()
    then()
  })
}

export async function convertFirst(desk: Desk, turn: Turn = turnedByWorker): Promise<void> {
  await new Promise<void>((resolve) => once(desk.work, () => desk.work.seen.get().isReady, resolve))
  const seen = desk.work.seen.get()
  const [only, ...others] = seen.entries.filter(({ kind }) => kind !== 'folder')
  if (seen.main !== '' || !mayWrite(seen) || !only || others.length > 0 || !isDocument(only.path)) return
  await convert(desk, only, '', turn)
}
