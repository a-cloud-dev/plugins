import type { ChangeSet, Text } from '@codemirror/state'
import { narrowed, proposalOf, touches, wideHunks, type Hunk, type Proposal, type Wide } from './hunks.ts'
import { mayWrite } from './given.ts'
import { bytesOf } from './pieces.ts'
import { quoteOf, placeOf, type Remark } from './remarks.ts'
import type { Workspace } from './workspace.ts'

type Known = { id: string | null; file: string; from: number; to: number; sent: Wide }
type Step = () => Promise<boolean>

const REST_MS = 1200
const MOST_PUT = 45_000

export class Proposing {
  private readonly work: Workspace
  private known: Known[] = []
  private timer: number | null = null
  private isBusy = false
  private readonly refused = new Set<string>()

  constructor(work: Workspace) {
    this.work = work
    document.addEventListener('visibilitychange', () => document.hidden && void this.settle())
  }

  get isWaiting(): boolean {
    return this.timer !== null || this.isBusy
  }

  get isStuck(): boolean {
    return this.refused.size > 0 && this.work.proposals().some(([, proposal]) => wideHunks(proposal).some(({ wide }) => this.refused.has(wide.put)))
  }

  has(id: string): boolean {
    return this.known.some((one) => one.id === id)
  }

  forget(): void {
    this.known = []
  }

  private own(file: string): Remark[] {
    const { me, remarks } = this.work.seen.get()
    return remarks.filter((one) => one.entry === file && one.author === me && one.kind === 'change' && this.work.talk.isOpen(one))
  }

  begin(file: string, base: Text): Proposal {
    this.known = this.known.filter((one) => one.file !== file)
    const taken: Hunk[] = []
    for (const remark of this.own(file)) {
      const place = placeOf(base, remark)
      const hunk = place && quoteOf(base, place.from, place.to) === remark.quote ? narrowed(base, { ...place, put: remark.put }) : null
      if (!place || !hunk || taken.some((one) => touches(one, hunk))) continue
      taken.push(hunk)
      this.known.push({ id: remark.id, file, from: hunk.from, to: hunk.to, sent: { ...place, put: remark.put, quote: base.sliceString(place.from, place.to) } })
    }
    return proposalOf(base, taken)
  }

  leaving(file: string, theirs: ChangeSet): Pick<Hunk, 'from' | 'to'>[] {
    const open = new Set(this.own(file).map(({ id }) => id))
    const gone = this.known.filter((one) => one.file === file && one.id !== null && !open.has(one.id))
    this.known = this.known.filter((one) => !gone.includes(one))
    for (const one of this.known) if (one.file === file) [one.from, one.to] = [theirs.mapPos(one.from, -1), theirs.mapPos(one.to, 1)]
    return gone
  }

  met(): string[] {
    for (const one of this.known) {
      if (one.id !== null) continue
      one.id = this.own(one.file).find(({ id, put, quote }) => put === one.sent.put && one.sent.quote.startsWith(quote) && !this.has(id))?.id ?? null
      if (one.id !== null) this.soon()
    }
    const files = this.known.filter(({ id, file }) => id !== null && !this.own(file).some((remark) => remark.id === id)).map(({ file }) => file)
    return [...new Set(files)]
  }

  soon(): void {
    if (this.timer !== null) window.clearTimeout(this.timer)
    this.timer = window.setTimeout(() => void this.settle(), REST_MS)
  }

  readonly turn = async (): Promise<void> => {
    const { isSuggesting } = this.work.seen.get()
    if (isSuggesting) await this.settle()
    if (mayWrite(this.work.seen.get())) this.work.suggest(!isSuggesting)
  }

  async settle(): Promise<void> {
    if (this.timer !== null) window.clearTimeout(this.timer)
    this.timer = null
    if (this.isBusy) return this.soon()
    this.isBusy = true
    this.work.tellSaving()
    for (let step = this.next(); step; step = this.next()) if (!(await step())) break
    this.isBusy = false
    this.work.tellSaving()
  }

  private next(): Step | null {
    for (const [file, proposal] of this.work.proposals()) {
      const left = new Set(this.known.filter((one) => one.file === file))
      for (const { hunk, wide } of wideHunks(proposal)) {
        const one = [...left].find((known) => touches(known, hunk))
        if (one && this.refused.has(wide.put)) left.delete(one)
        if (this.refused.has(wide.put)) continue
        if (!one) return () => this.add(file, hunk, wide)
        left.delete(one)
        const isSame = one.sent.put === wide.put && one.sent.quote === wide.quote
        if (!isSame && one.id !== null) return () => this.change(one, hunk, wide)
      }
      const [gone] = [...left].filter(({ id }) => id !== null)
      if (gone) return () => this.remove(gone)
    }
    return null
  }

  private async add(file: string, { from, to }: Hunk, sent: Wide): Promise<boolean> {
    const one: Known = { id: null, file, from, to, sent }
    this.known.push(one)
    const { done } = await this.work.asking.ask('remark', { do: 'add', entry: file, body: '', ...sent })
    if (!done) this.known = this.known.filter((other) => other !== one)
    return done || this.isSkipped(sent)
  }

  private async change(one: Known, { from, to }: Hunk, sent: Wide): Promise<boolean> {
    Object.assign(one, { from, to, sent })
    return (await this.work.asking.ask('remark', { do: 'change', id: one.id, ...sent })).done || this.isSkipped(sent)
  }

  private isSkipped({ put }: Wide): boolean {
    if (bytesOf(JSON.stringify(put.split('\n'))) <= MOST_PUT) return false
    this.refused.add(put)
    return true
  }

  private async remove(one: Known): Promise<boolean> {
    this.known = this.known.filter((other) => other !== one)
    return (await this.work.asking.ask('remark', { do: 'delete', id: one.id })).done
  }
}
