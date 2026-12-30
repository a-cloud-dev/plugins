import { folderOf, logFromRoot, placesFromRoot } from './folder.ts'
import { Helpers, type Said } from './helpers.ts'
import { ran, type Ran, type Work } from './program.ts'
import type { FormatName, Tools } from './tools.ts'

const PASSES = 6
const ROOMIER = 12_000_000
const LISTS = /\.(bbl|ind|gls|acr|nls)$/
const PASSING = /\.(pdf|log|xdv|blg|bcf|ilg|glg|alg|slg|nlg|run\.xml|synctex\.gz|synctex\(busy\)|fls)$/

export type Order = { main: string; format: FormatName; isDraft: boolean; stopsAtFirst: boolean; isFirst?: boolean }
export type Outcome = {
  pdf?: Uint8Array
  synctex?: Uint8Array
  log: string
  helpers: Said[]
  passes: number
  isDone: boolean
  hasFailed: boolean
}

const same = (one: Uint8Array | undefined, other: Uint8Array): boolean =>
  one !== undefined && one.length === other.length && one.every((byte, at) => byte === other[at])

export type Kept = { left: Work; seen: [string, string][]; room: number; last: string }

export type Early = { pdf: Uint8Array }
export type Tell = (step: string | Early) => void

export const stemOf = (main: string): string => main.slice(main.lastIndexOf('/') + 1).replace(/\.[^.]*$/, '')

export class Desk {
  private readonly tools: Tools
  private readonly helpers: Helpers
  private readonly project: Work = new Map()
  private left: Work = new Map()
  private room = 0
  private last = ''

  constructor(tools: Tools) {
    this.tools = tools
    this.helpers = new Helpers(tools)
  }

  put(files: Work, gone: readonly string[]): void {
    for (const [path, bytes] of files) this.project.set(path, bytes)
    for (const path of gone) this.project.delete(path)
  }

  get kept(): Kept {
    return { left: this.left, seen: this.helpers.kept, room: this.room, last: this.last }
  }

  get made(): [string, Uint8Array][] {
    return [...this.left]
  }

  get lists(): [string, Uint8Array][] {
    return [...this.left].filter(([path]) => LISTS.test(path))
  }

  resume({ left, seen, room, last }: Kept): void {
    this.left = left
    this.room = room
    this.last = last
    this.helpers.resume(seen)
  }

  clear(): void {
    this.left = new Map()
    this.helpers.forget()
  }

  async typeset(order: Order, tell: Tell): Promise<Outcome> {
    const kind = `${order.format} ${order.main}`
    if (kind !== this.last) this.clear()
    this.last = kind
    const wasClean = this.left.size === 0
    try {
      await this.tools.ready?.(order.format, this.project)
      const first = await this.attempt(order, tell)
      if (first.pdf !== undefined || wasClean || !first.hasFailed) return first
      this.clear()
      return await this.attempt(order, tell)
    } finally {
      this.tools.shelves.rest()
    }
  }

  private async attempt(order: Order, tell: Tell): Promise<Outcome> {
    let passes = 0
    let isDone = false
    let made: Ran
    do {
      passes += 1
      tell('tex')
      const before = this.left
      made = await this.pass(order)
      this.left = this.own(made.files)
      if (this.hasStopped(order, made)) break
      if (passes === 1 && order.isFirst) await this.early(order, made, tell)
      await this.helpers.run(made.files, order.format, folderOf(order.main), tell)
      this.left = this.own(made.files)
      isDone = this.settled(before)
    } while (!isDone && passes < PASSES)
    return this.finished(order, made, passes, isDone, tell)
  }

  private own(files: Work): Work {
    return new Map([...files].filter(([path]) => !this.project.has(path)))
  }

  private settled(before: Work): boolean {
    const counts = [...this.left].filter(([path]) => !PASSING.test(path))
    return counts.every(([path, bytes]) => same(before.get(path), bytes))
  }

  private hasStopped({ main, format }: Order, { files }: Ran): boolean {
    return !files.has(`${folderOf(main)}${stemOf(main)}.${format === 'xelatex' ? 'xdv' : 'pdf'}`)
  }

  private async pass({ main, format, isDraft, stopsAtFirst }: Order): Promise<Ran> {
    const work: Work = new Map([...this.left].filter(([path]) => !/\.(pdf|xdv|log)$/.test(path)))
    for (const [path, bytes] of this.project) work.set(path, bytes)
    const folder = folderOf(main)
    const name = main.slice(folder.length)
    const drafts = isDraft ? [`\\PassOptionsToPackage{draft}{graphicx}\\input{${name}}`] : [name]
    const args = [
      `-fmt=${format}`,
      '-interaction=nonstopmode',
      '-file-line-error',
      '-synctex=1',
      `-jobname=${stemOf(main)}`,
      ...(format === 'xelatex' ? ['-no-pdf'] : []),
      ...(stopsAtFirst ? ['-halt-on-error'] : []),
      ...drafts,
    ]
    const program = await this.tools.program(format === 'xelatex' ? 'xetex' : 'pdftex')
    const extra = await this.tools.base(format)
    const run = (): Promise<Ran> => ran(program, this.tools.shelves, { name: format, args, work, folder, extra, room: this.room })
    const made = await run()
    if (this.room > 0 || !/capacity exceeded, sorry \[main memory/.test(made.said)) return made
    this.room = ROOMIER
    return run()
  }

  private async early(order: Order, made: Ran, tell: Tell): Promise<void> {
    const pdf = (await this.pages(order, made)).get(`${folderOf(order.main)}${stemOf(order.main)}.pdf`)
    if (pdf) tell({ pdf })
  }

  private async pages({ main, format }: Order, { files }: Ran): Promise<Work> {
    const folder = folderOf(main)
    if (format !== 'xelatex' || !files.has(`${folder}${stemOf(main)}.xdv`)) return files
    const args = ['-q', '-o', `${stemOf(main)}.pdf`, `${stemOf(main)}.xdv`]
    const extra = await this.tools.base(format)
    const work = new Map([...files].map(([path, bytes]): [string, Uint8Array] => [path, bytes.slice()]))
    return (await ran(await this.tools.program('xdvipdfmx'), this.tools.shelves, { name: 'xdvipdfmx', args, work, folder, extra })).files
  }

  private async finished(order: Order, made: Ran, passes: number, isDone: boolean, tell: Tell): Promise<Outcome> {
    const folder = folderOf(order.main)
    const stem = `${folder}${stemOf(order.main)}`
    if (order.format === 'xelatex') tell('pdf')
    const files = await this.pages(order, made)
    return {
      pdf: files.get(`${stem}.pdf`),
      synctex: await placesFromRoot(files.get(`${stem}.synctex.gz`), folder),
      log: logFromRoot(new TextDecoder().decode(files.get(`${stem}.log`)) || made.said, folder),
      helpers: [...this.helpers.said.values()],
      passes,
      isDone,
      hasFailed: made.code !== 0,
    }
  }
}
