import { zipSync, type Zippable } from 'fflate'
import { isHidden } from '../core/linked.ts'
import { Past, type Moment, type Old } from '../core/past.ts'
import { whole } from '../core/whole.ts'
import { said, type Words } from '../core/words.ts'
import type { Workspace } from '../core/workspace.ts'
import type { Around } from './around.ts'

const AT_ONCE = 6
const TRIES = 8
const PAUSE_MS = 400
const encoder = new TextEncoder()

type Packed = { files: Zippable; missing: string[]; hasLinked: boolean }

export async function read({ surface }: Workspace, blob: string): Promise<Uint8Array> {
  for (let turn = 1; ; turn += 1) {
    try {
      return new Uint8Array(await surface.read(blob))
    } catch (cause) {
      if (turn === TRIES) throw cause
      await new Promise((resolve) => setTimeout(resolve, PAUSE_MS))
    }
  }
}

async function now(work: Workspace): Promise<Packed> {
  const files: Zippable = {}
  for (const source of work.sources()) files[source.path] = 'text' in source ? encoder.encode(source.text.toString()) : [await read(work, source.blob), { level: 0 }]
  return { files, missing: work.seen.get().entries.filter(isHidden).map(({ path }) => path), hasLinked: false }
}

async function then(work: Workspace, version: string): Promise<Packed> {
  const past = new Past(work.asking)
  const files: Zippable = {}
  const missing: string[] = []
  let hasLinked = false
  const pack = async ({ path, kind, blob: kept }: Old): Promise<void> => {
    if (kind === 'text') return void (files[path] = encoder.encode(await past.text(version, path)))
    const today = kind === 'linked' ? work.at(path) : undefined
    const blob = kind === 'linked' ? (today?.kind === 'linked' ? today.blob : null) : kept
    if (!blob) return void missing.push(path)
    files[path] = [await read(work, blob), { level: 0 }]
    hasLinked ||= kind === 'linked'
  }
  const waiting = (await past.files(version)).filter(({ kind }) => kind !== 'folder')
  await Promise.all(Array.from({ length: AT_ONCE }, async () => {
    for (let one = waiting.shift(); one; one = waiting.shift()) await pack(one)
  }))
  return { files, missing: missing.toSorted(), hasLinked }
}

export async function zip({ work, tell }: Pick<Around, 'work' | 'tell'>, moment: Moment | null = null): Promise<void> {
  const { theme } = work.surface
  const say = (words: Words) => tell(said(words, theme.locale))
  const { title } = work.seen.get()
  const name = moment ? `${title}, ${moment.label || new Date(moment.at).toLocaleString(theme.locale, { dateStyle: 'medium', timeStyle: 'short' })}` : title
  try {
    if (!moment && !(await whole(work))) return say(['A file is still arriving. Try again in a moment.', 'Eine Datei kommt noch an. Versuch es gleich noch einmal.'])
    const { files, missing, hasLinked } = await (moment ? then(work, moment.id) : now(work))
    await work.surface.download(`${name.replace(/[/\\:]/g, '-')}.zip`, new Blob([new Uint8Array(zipSync(files))], { type: 'application/zip' }))
    const [en, de] = hasLinked ? ['The zip has the linked files as they are today. ', 'Die Zip-Datei hat die verknüpften Dateien, wie sie heute sind. '] : ['', '']
    if (missing.length === 0) return hasLinked ? say([en, de]) : undefined
    const paths = missing.join(', ')
    if (moment) say([`${en}Not in the zip, as it lies in Files and is not here any more or not for you: ${paths}`, `${de}Nicht in der Zip-Datei, weil es in Dateien liegt und hier nicht mehr oder nicht für dich da ist: ${paths}`])
    else say([`Not in the zip, as you may not see it in Files: ${paths}`, `Nicht in der Zip-Datei, weil du es in Dateien nicht sehen darfst: ${paths}`])
  } catch {
    say(['The zip file could not be made. Try again.', 'Die Zip-Datei ließ sich nicht anlegen. Versuch es noch einmal.'])
  }
}

const isInside = (path: string): boolean => !/[\\:\0]/.test(path) && path.split('/').every((part) => part !== '' && part !== '.' && part !== '..')

type Lists = { runner: { lists: () => Promise<[string, Uint8Array][] | null> } }

export async function forJournal({ work, tell, runner }: Pick<Around, 'work' | 'tell'> & Lists): Promise<void> {
  const { theme } = work.surface
  const say = (words: Words) => said(words, theme.locale)
  const lists = await runner.lists()
  if (!lists) return tell(say(['The pages have to be finished and without errors first. Press “Typeset” and try again.', 'Die Seiten müssen erst fertig und ohne Fehler sein. Drück „Setzen“ und versuch es noch einmal.']))
  try {
    const { files, missing } = await now(work)
    const all = { ...Object.fromEntries(lists.filter(([path]) => isInside(path))), ...files }
    await work.surface.download(`${work.seen.get().title}, ${say(['to send', 'zum Einreichen'])}.zip`.replace(/[/\\:]/g, '-'), new Blob([new Uint8Array(zipSync(all))], { type: 'application/zip' }))
    if (missing.length > 0) tell(say([`Not in the zip, as you may not see it in Files: ${missing.join(', ')}`, `Nicht in der Zip-Datei, weil du es in Dateien nicht sehen darfst: ${missing.join(', ')}`]))
  } catch {
    tell(say(['The zip file could not be made. Try again.', 'Die Zip-Datei ließ sich nicht anlegen. Versuch es noch einmal.']))
  }
}
