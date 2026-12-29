import { cited } from './biber.ts'
import { within } from './folder.ts'
import { ran, type Work } from './program.ts'
import type { FormatName, Tools } from './tools.ts'

const text = (bytes: Uint8Array | undefined): string => new TextDecoder('latin1').decode(bytes)
const without = (path: string): string => path.replace(/\.[^./]*$/, '')

export function withEndings(work: Work): Work {
  const isAsked = [...work].some(([path, bytes]) => path.endsWith('.aux') && /\\bibdata\{[^}]*\.bib\b/.test(text(bytes)))
  if (!isAsked) return work
  return new Map([...work, ...[...work].filter(([path]) => path.endsWith('.bib')).map(([path, bytes]): [string, Uint8Array] => [`${path}.bib`, bytes])])
}

const INDEXES = [
  { from: 'idx', to: 'ind', log: 'ilg', style: '' },
  { from: 'glo', to: 'gls', log: 'glg', style: 'ist' },
  { from: 'acn', to: 'acr', log: 'alg', style: 'ist' },
  { from: 'slo', to: 'sls', log: 'slg', style: 'ist' },
  { from: 'nlo', to: 'nls', log: 'nlg', style: 'nomencl.ist' },
] as const

export type Said = { helper: string; said: string; failed: boolean }

export class Helpers {
  private readonly seen = new Map<string, string>()
  private readonly tools: Tools
  readonly said = new Map<string, Said>()

  constructor(tools: Tools) {
    this.tools = tools
  }

  get kept(): [string, string][] {
    return [...this.seen]
  }

  resume(kept: [string, string][]): void {
    for (const [name, given] of kept) this.seen.set(name, given)
  }

  forget(): void {
    this.seen.clear()
    this.said.clear()
  }

  async run(work: Work, format: FormatName, folder: string, tell: (step: string) => void): Promise<void> {
    await this.biber(work, folder, tell)
    await this.bibtex(work, format, folder, tell)
    await this.indexes(work, format, folder, tell)
  }

  private isNew(name: string, given: string): boolean {
    if (this.seen.get(name) === given) return false
    this.seen.set(name, given)
    return true
  }

  private sources(work: Work): string {
    return [...work].filter(([path]) => /\.(bib|bst)$/i.test(path)).map(([path, bytes]) => `${path}\n${text(bytes)}`).join('\n')
  }

  private keep(work: Work, name: string, helper: string, made: { code: number; said: string; files: Work }, endings: readonly string[]): void {
    this.said.set(name, { helper, said: made.said, failed: made.code !== 0 })
    for (const [path, bytes] of made.files) if (endings.some((ending) => path.endsWith(`.${ending}`))) work.set(path, bytes)
  }

  private async biber(work: Work, folder: string, tell: (step: string) => void): Promise<void> {
    for (const path of [...work.keys()].filter((name) => name.endsWith('.bcf'))) {
      if (!this.isNew(path, text(work.get(path)) + this.sources(work))) continue
      tell('biber')
      this.keep(work, path, 'biber', await cited(await this.tools.biber(), without(path), work, folder), ['bbl', 'blg'])
    }
  }

  private async bibtex(work: Work, format: FormatName, folder: string, tell: (step: string) => void): Promise<void> {
    const isCited = (path: string): boolean => path.endsWith('.aux') && /\\bibdata\{/.test(text(work.get(path)))
    const auxes = [...work.keys()].filter(isCited)
    const wanted = [...work].filter(([path]) => path.endsWith('.aux')).flatMap(([, bytes]) => text(bytes).match(/\\(?:citation|bibdata|bibstyle)\{[^}]*\}/g) ?? [])
    for (const path of auxes) {
      if (work.has(`${without(path)}.bcf`) || !this.isNew(path, wanted.join('\n') + this.sources(work))) continue
      tell('bibtex')
      const made = await ran(await this.tools.program('bibtex8'), this.tools.shelves, {
        name: 'bibtex8',
        args: ['--wolfgang', '--traditional', within(without(path), folder)],
        work: withEndings(work),
        folder,
        extra: await this.tools.base(format),
      })
      this.keep(work, path, 'bibtex', { ...made, code: made.code > 1 ? made.code : 0 }, ['bbl', 'blg'])
    }
  }

  private async indexes(work: Work, format: FormatName, folder: string, tell: (step: string) => void): Promise<void> {
    for (const { from, to, log, style } of INDEXES) {
      for (const path of [...work.keys()].filter((name) => name.endsWith(`.${from}`))) {
        const stem = without(path)
        const near = within(stem, folder)
        const list = style === 'ist' ? `${stem}.ist` : style
        if (style === 'ist' && !work.has(list)) continue
        if (!this.isNew(path, text(work.get(path)) + text(work.get(list)))) continue
        tell('makeindex')
        const made = await ran(await this.tools.program('makeindex'), this.tools.shelves, {
          name: 'makeindex',
          args: [...(style === '' ? [] : ['-s', style === 'ist' ? within(list, folder) : list]), '-t', `${near}.${log}`, '-o', `${near}.${to}`, within(path, folder)],
          work,
          folder,
          extra: await this.tools.base(format),
        })
        this.keep(work, path, 'makeindex', made, [to, log])
      }
    }
  }
}
