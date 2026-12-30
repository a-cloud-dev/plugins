import type { Content, Shelf, Stored } from '../live/roles.ts'
import type { Measure } from '../model/layout.ts'
import type { Paged } from './desk.ts'
import type { Pictures } from './pictures.ts'
import { opened } from './read.ts'
import { written } from './write.ts'

const SPLIT = '"appState":'
type Inside = { readonly pictures: string[]; readonly missing: string[] }

const keysOf = (things: Content['things']): string[] => [...new Set(things.flatMap(({ picture }) => picture ?? []))]
const bytesOf = (text: string): number => new Blob([text]).size

export class FileShelf implements Shelf {
  private kept = { version: '', start: '' }
  private lacking = new Set<string>()

  constructor(private page: Paged, private pictures: Pictures, private measure: Measure) {}

  first = (): Promise<Content> => this.read(this.page.area.data.version)

  load = async (): Promise<Content> => {
    const answer = await this.page.ask('fresh')
    if (typeof answer?.version !== 'string') throw new Error('not there')
    return this.read(answer.version)
  }

  private async read(version: string): Promise<Content> {
    const bytes = await this.page.file('content')
    if (!bytes) throw new Error('not there')
    const text = new TextDecoder().decode(bytes)
    const { things, pictures, meta } = opened(text)
    this.pictures.take(pictures)
    this.lacking = new Set(keysOf(things).filter((key) => !pictures.has(key)))
    const at = text.indexOf(SPLIT)
    this.kept = { version, start: at > 0 ? text.slice(0, at) : '' }
    return { version, things, meta }
  }

  store = async ({ things, meta }: Omit<Content, 'version'>, version: string): Promise<Stored> => {
    const keys = keysOf(things)
    const missing = await this.missing(keys)
    if (missing.some((key) => !this.lacking.has(key))) return { outcome: 'missing', version: null }
    const inside = { pictures: keys.filter((key) => !missing.includes(key)), missing }
    const { start, end } = written(things, meta, this.pictures.urls, this.measure)
    const isEnd = this.kept.version === version && this.kept.start === start
    const first = await this.send(isEnd ? [end] : [start, end], version, isEnd ? bytesOf(start) : null, inside)
    const stored = first === 'whole' ? await this.send([start, end], version, null, inside) : first
    if (stored === 'whole') return { outcome: 'failed', version: null }
    if (stored.version) {
      this.kept = { version: stored.version, start }
      this.lacking = new Set(missing)
    }
    return stored
  }

  async copy({ things, meta }: Omit<Content, 'version'>): Promise<{ upload: string; isBare: boolean }> {
    const missing = await this.missing(keysOf(things))
    const { start, end } = written(things, meta, this.pictures.urls, this.measure)
    const upload = await this.page.area.upload(this.page.area.data.name, new Blob([start, end], { type: 'application/json' }))
    return { upload, isBare: missing.length > 0 }
  }

  private async missing(keys: readonly string[]): Promise<string[]> {
    const wanted = keys.filter((key) => !this.pictures.urls.has(key))
    await Promise.all(wanted.map((key) => this.pictures.held(key).catch(() => null)))
    const come = wanted.filter((key) => this.pictures.urls.has(key))
    come.forEach((key) => this.pictures.renew(key))
    return wanted.filter((key) => !come.includes(key))
  }

  private async send(parts: readonly string[], version: string, kept: number | null, inside: Inside): Promise<Stored | 'whole'> {
    const upload = await this.page.area.upload('board.excalidraw', new Blob([...parts], { type: 'application/json' }))
    const answer = await this.page.ask('save', { uploads: [upload], version, kept, ...inside })
    const outcome = answer?.outcome
    if (outcome === 'saved' && typeof answer?.version === 'string') return { outcome, version: answer.version }
    if (outcome === 'whole') return 'whole'
    return { outcome: outcome === 'conflict' || outcome === 'refused' ? outcome : 'failed', version: null }
  }
}
