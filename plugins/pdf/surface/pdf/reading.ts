import { Engine } from '../../../../kit/shared/surface/engine.ts'
import type { Words } from '../core/words.ts'
import type { Host } from './host.ts'
import { leansOf, MEASURED, readPages, scaleOf, type Reader, type Scan, type Table } from './scans.ts'

export const LANGUAGES: readonly { id: string; words: Words }[] = [
  { id: 'deu+eng', words: ['German and English', 'Deutsch und Englisch'] },
  { id: 'fra', words: ['French', 'Französisch'] },
  { id: 'ita', words: ['Italian', 'Italienisch'] },
  { id: 'nld', words: ['Dutch', 'Niederländisch'] },
  { id: 'pol', words: ['Polish', 'Polnisch'] },
  { id: 'por', words: ['Portuguese', 'Portugiesisch'] },
  { id: 'spa', words: ['Spanish', 'Spanisch'] },
  { id: 'tur', words: ['Turkish', 'Türkisch'] },
]
const MOST_READERS = 3

export type Outcome = { pages: number; words: number; empty: number }

async function modelsOf(assets: string, language: string): Promise<Record<string, Uint8Array>> {
  const load = async (language: string) => {
    const answer = await fetch(new URL(`${language}.bin`, assets))
    if (!answer.ok) throw new Error('reader')
    return [language, new Uint8Array(await answer.arrayBuffer())] as const
  }
  return Object.fromEntries(await Promise.all(language.split('+').map(load)))
}

async function readerOf(assets: string): Promise<Reader> {
  const engine = await Engine.start('reader', assets, () => undefined)
  return {
    learn: (models) => engine.call('learn', models),
    read: (picture, turn) => engine.call<Table>('read', picture, turn),
    lean: (picture) => engine.call<number>('lean', picture),
    stop: () => engine.stop(),
  }
}

export async function scansOf({ session }: Host): Promise<Scan[] | null> {
  return (await session.ready()) ? session.ask<Scan[]>({ ask: 'scans' }) : null
}

type Watch = { stopped: AbortSignal; onRead: (done: number) => void }

function workOn({ session, surface }: Host, pages: readonly number[], watch: Watch, dots?: number) {
  const picture = async (page: number) => {
    const sheet = session.store.get().view.pages[page]
    if (!sheet) return null
    const scale = scaleOf(sheet.width, sheet.height, dots)
    const drawn = await session.pictureOf(page, scale)
    return drawn && { picture: drawn, scale }
  }
  const readers = Math.max(1, Math.min(MOST_READERS, (navigator.hardwareConcurrency || 2) - 1))
  return { pages, readers, start: () => readerOf(surface.assets), picture, ...watch }
}

export async function readScans(host: Host, scans: readonly Scan[], language: string, watch: Watch): Promise<Outcome | null> {
  const { session, surface } = host
  const waiting = scans.filter(({ read }) => !read).map(({ page }) => page)
  const found = await readPages({ ...workOn(host, waiting, watch), models: () => modelsOf(surface.assets, language) }).catch(() => (session.refuse('reader'), null))
  if (!found) return null
  const pages = found.filter(({ words }) => words.length > 0)
  const words = pages.reduce((sum, page) => sum + page.words.length, 0)
  if (pages.length > 0 && !(await session.act({ on: 'scan', do: 'lay', pages }))) return null
  return { pages: pages.length, words, empty: found.length - pages.length }
}

export async function straightenScans(host: Host, scans: readonly Scan[], watch: Watch): Promise<number | null> {
  const { session } = host
  const work = workOn(host, scans.map(({ page }) => page), watch, MEASURED)
  const pages = await leansOf(work).catch(() => (session.refuse('reader'), null))
  if (!pages || watch.stopped.aborted) return null
  if (pages.length > 0 && !(await session.act({ on: 'scan', do: 'straighten', pages }))) return null
  return pages.length
}

export async function cleanScans({ session }: Host, scans: readonly Scan[], level: number): Promise<number | null> {
  const done = await session.act({ on: 'scan', do: 'clean', pages: scans.map(({ page }) => page), level })
  return done && (done.cleaned?.length ?? 0)
}
