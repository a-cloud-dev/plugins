import { Engine } from '../core/engine.ts'
import type { Words } from '../core/words.ts'
import type { Host } from './host.ts'
import { readPages, scaleOf, type Reader, type Scan, type Table } from './scans.ts'

export const LANGUAGES: readonly { id: string; words: Words }[] = [
  { id: 'deu+eng', words: ['German and English', 'Deutsch und Englisch'] },
  { id: 'fra', words: ['French', 'Französisch'] },
  { id: 'ita', words: ['Italian', 'Italienisch'] },
  { id: 'por', words: ['Portuguese', 'Portugiesisch'] },
  { id: 'spa', words: ['Spanish', 'Spanisch'] },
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
    stop: () => engine.stop(),
  }
}

export async function scansOf({ session }: Host): Promise<Scan[] | null> {
  return (await session.ready()) ? session.ask<Scan[]>({ ask: 'scans' }) : null
}

export async function readScans({ session, surface }: Host, scans: readonly Scan[], language: string, stopped: AbortSignal, onRead: (done: number) => void): Promise<Outcome | null> {
  const picture = async (page: number) => {
    const sheet = session.store.get().view.pages[page]
    if (!sheet) return null
    const scale = scaleOf(sheet.width, sheet.height)
    const drawn = await session.pictureOf(page, scale)
    return drawn && { picture: drawn, scale }
  }
  const work = {
    pages: scans.filter(({ read }) => !read).map(({ page }) => page),
    readers: Math.max(1, Math.min(MOST_READERS, (navigator.hardwareConcurrency || 2) - 1)),
    start: () => readerOf(surface.assets),
    models: () => modelsOf(surface.assets, language),
    picture,
    stopped,
    onRead,
  }
  const found = await readPages(work).catch(() => (session.refuse('reader'), null))
  if (!found) return null
  const pages = found.filter(({ words }) => words.length > 0)
  const words = pages.reduce((sum, page) => sum + page.words.length, 0)
  if (pages.length > 0 && !(await session.act({ on: 'scan', do: 'lay', pages }))) return null
  return { pages: pages.length, words, empty: found.length - pages.length }
}
