import { setDiagnostics, type Diagnostic } from '@codemirror/lint'
import { said } from '../core/words.ts'
import { Store } from '../core/store.ts'
import type { Workspace } from '../core/workspace.ts'
import { troublesIn, troublesOf, type Trouble } from './log.ts'
import { isQuiet, plainly } from './plain.ts'
import { Typesetter, wasStopped, type Order, type Outcome, type Spot } from './typesetter.ts'

export type Running = {
  isBusy: boolean
  step: string
  pdf: Uint8Array<ArrayBuffer> | null
  isOld: boolean
  log: string
  troubles: readonly Trouble[]
  fault: 'unloaded' | 'broken' | null
  took: number
  isAuto: boolean
  isDraft: boolean
  spots: readonly Spot[]
  turn: number
}

const START: Running = { isBusy: false, step: '', pdf: null, isOld: false, log: '', troubles: [], fault: null, took: 0, isAuto: true, isDraft: false, spots: [], turn: 0 }
const PAUSE_MS = 1200
const ORDER = { error: 0, warning: 1, hint: 2 }

export class Runner {
  readonly state = new Store<Running>(START)
  private readonly work: Workspace
  private readonly typesetter: Typesetter
  private timer: ReturnType<typeof setTimeout> | null = null
  private isWanted = false

  constructor(work: Workspace) {
    this.work = work
    this.typesetter = new Typesetter(work.surface)
    this.typesetter.prepare()
    work.onEdited(() => this.soon())
  }

  soon(): void {
    if (!this.state.get().isAuto) return
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => void this.run(), PAUSE_MS)
  }

  async run(isFresh = false): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    if (this.state.get().isBusy) {
      this.isWanted = true
      return
    }
    const { main, program, isReady } = this.work.seen.get()
    if (!isReady || main === '') return
    this.isWanted = false
    this.state.change({ isBusy: true, step: '', fault: null })
    const order: Order = { main, format: program === 'xetex' ? 'xelatex' : 'pdflatex', isDraft: this.state.get().isDraft, stopsAtFirst: false }
    const start = performance.now()
    try {
      this.finished(await this.typesetter.typeset(this.work.sources(), order, isFresh, (step) => this.state.change({ step })), performance.now() - start)
    } catch (cause) {
      this.state.change({ isBusy: false, fault: this.state.get().step === '' && !wasStopped(cause) ? 'unloaded' : 'broken' })
      if (wasStopped(cause)) this.state.change({ fault: this.state.get().step === 'stopped' ? null : 'broken' })
    }
    if (this.isWanted) void this.run()
  }

  stop(): void {
    this.isWanted = false
    this.state.change({ step: 'stopped' })
    this.typesetter.stop()
  }

  private finished({ pdf, log, helpers }: Outcome, took: number): void {
    const known = new Set(this.work.seen.get().entries.map(({ path }) => path))
    const found = [...troublesIn(log), ...helpers.flatMap(({ helper, said }) => troublesOf(helper, said))].filter((one) => !isQuiet(one))
    const troubles = found
      .map((one) => ({ ...one, path: known.has(one.path) ? one.path : '' }))
      .sort((one, other) => ORDER[one.level] - ORDER[other.level])
    const said = helpers.map(({ helper, said }) => `\n\n${helper}\n${said}`).join('')
    const before = this.state.get()
    this.state.change({ isBusy: false, log: log + said, troubles, took, isOld: !pdf, pdf: pdf ?? before.pdf, spots: [], turn: before.turn + 1 })
    this.mark()
  }

  mark(): void {
    const view = this.work.editor
    const path = this.work.entry(this.work.seen.get().active)?.path
    if (!view || !path) return
    const { doc } = view.state
    const locale = this.work.surface.theme.locale
    const marks = this.state.get().troubles.flatMap((one): Diagnostic[] => {
      if (one.path !== path || one.line < 1 || one.line > doc.lines) return []
      const line = doc.line(one.line)
      const near = one.near.trim().split(/\s+/).at(-1) ?? ''
      const at = near ? line.text.lastIndexOf(near) : -1
      const from = at < 0 ? line.from + (/^\s*/.exec(line.text)?.[0].length ?? 0) : line.from + at
      const words = plainly(one)
      return [{ from, to: at < 0 ? line.to : from + near.length, severity: one.level === 'hint' ? 'info' : one.level, message: words ? said(words, locale) : one.message }]
    })
    view.dispatch(setDiagnostics(view.state, marks))
  }

  async show(): Promise<void> {
    const place = this.work.place()
    if (place) this.state.change({ spots: await this.typesetter.spots(place.path, place.line) })
  }

  async line(page: number, x: number, y: number): Promise<boolean> {
    const found = await this.typesetter.line(page, x, y)
    if (found) this.work.go(found.path, found.line)
    return found !== null
  }
}
