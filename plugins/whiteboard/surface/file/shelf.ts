import type { Content, Shelf, Stored } from '../live/roles.ts'
import type { Measure } from '../model/layout.ts'
import type { Page } from './desk.ts'
import type { Pictures } from './pictures.ts'
import { opened } from './read.ts'
import { written } from './write.ts'

const SPLIT = '"appState":'
const bytesOf = (text: string): number => new Blob([text]).size

export class FileShelf implements Shelf {
  private kept = { version: '', start: '' }

  constructor(private page: Page, private pictures: Pictures, private measure: Measure) {}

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
    const at = text.indexOf(SPLIT)
    this.kept = { version, start: at > 0 ? text.slice(0, at) : '' }
    return { version, things, meta }
  }

  store = async ({ things, meta }: Omit<Content, 'version'>, version: string): Promise<Stored> => {
    await Promise.all([...new Set(things.flatMap(({ picture }) => picture ?? []))].filter((key) => !this.pictures.urls.has(key)).map((key) => this.pictures.load(key)))
    const { start, end } = written(things, meta, this.pictures.urls, this.measure)
    const isEnd = this.kept.version === version && this.kept.start === start
    const first = await this.send(isEnd ? [end] : [start, end], version, isEnd ? bytesOf(start) : null)
    const stored = first === 'whole' ? await this.send([start, end], version, null) : first
    if (stored === 'whole') return { outcome: 'failed', version: null }
    if (stored.version) this.kept = { version: stored.version, start }
    return stored
  }

  private async send(parts: readonly string[], version: string, kept: number | null): Promise<Stored | 'whole'> {
    const upload = await this.page.area.upload('board.excalidraw', new Blob([...parts], { type: 'application/json' }))
    const answer = await this.page.ask('save', { uploads: [upload], version, kept })
    const outcome = answer?.outcome
    if (outcome === 'saved' && typeof answer?.version === 'string') return { outcome, version: answer.version }
    if (outcome === 'whole') return 'whole'
    return { outcome: outcome === 'conflict' || outcome === 'refused' ? outcome : 'failed', version: null }
  }
}
