import type { LiveHandlers, LiveRoom } from '@a-cloud/ui/surface'
import { Bell, Queue } from '../core/bell.ts'
import { Store } from '../core/store.ts'
import type { Board } from '../model/board.ts'
import { metaText, type Changes } from '../model/change.ts'
import { freshId, type Plain } from '../model/thing.ts'
import { Carrier } from './carrier.ts'
import { Keeper } from './keeper.ts'
import { entryOf, Log, type Entry } from './log.ts'
import { isLeft, leftOf, NOTHING, put, Refused, withLeft, type Left } from './left.ts'
import { Members } from './members.ts'
import { type Closed, type Content, type Join, type Look, type Shared, type Shelf, type Times } from './roles.ts'
import { Sender } from './sender.ts'
import { Settler } from './settler.ts'

type Parts = { readonly join: Join; readonly shelf: Shelf; readonly board: Board; readonly onSignal: (from: string, data: unknown) => void; readonly onEnd?: () => void; readonly times?: Partial<Times> }

const TIMES: Times = { flush: 200, rest: 2000, longest: 15_000, known: 3000, retry: 1000 }
const PATIENCE = 4

export class Room {
  readonly store = new Store<Look>({ state: 'opening', saved: 'saved', writes: false, refused: 0, left: false, closed: null })
  readonly key = freshId(10)
  readonly members: Members
  live: LiveRoom | null = null
  private log = new Log()
  private bell = new Bell()
  private line = new Queue()
  private sender: Sender
  private carrier: Carrier
  private keeper: Keeper
  private times: Times
  private settler: Settler
  private isSettled = false
  private isShown = false
  private isLate = false
  isGreeted = false
  private refused = new Refused()
  left = NOTHING

  constructor(private parts: Parts, content: Content) {
    this.times = { ...TIMES, ...parts.times }
    this.members = new Members(this.key, () => this.live)
    this.sender = new Sender({
      room: () => this.live,
      log: this.log,
      bell: this.bell,
      answers: () => this.members.answers(),
      onEntry: (entry) => this.take(entry),
      onFull: () => this.keeper.full(),
      onCut: (isCut) => this.look(isCut),
      retry: this.times.retry,
      crowd: () => this.members.others.length,
    })
    const { board, shelf } = parts
    const shared: Shared = { board, shelf, log: this.log, bell: this.bell, members: this.members, sender: this.sender, store: this.store, times: this.times, live: () => this.live, isSettled: () => this.isSettled, refused: (changes) => this.refused.add(changes) }
    this.carrier = new Carrier(shared, this.key)
    this.keeper = new Keeper(shared, (text) => this.carrier.note(text), () => this.line.run(() => this.moved(null)), content.version)
    this.settler = new Settler(shared, this.key, content, (at, found) => this.sit(at, found), (found) => this.show(found))
    board.begin(content.things, content.meta)
  }

  async start(): Promise<void> {
    void this.wait()
    this.live = await this.parts.join(this.handlers())
    this.members.again()
  }

  private async wait(): Promise<void> {
    if (await this.bell.until(() => this.isSeen || this.sender.isShut, this.times.known * 2)) return
    this.isLate = true
    this.look(false)
  }

  soon(): void {
    this.carrier.soon()
  }

  tune(patch: Plain): Promise<boolean> {
    return this.carrier.note(metaText(patch))
  }

  keep(): Promise<void> {
    return this.keeper.keep()
  }

  get isQuiet(): boolean {
    return this.carrier.isQuiet
  }

  get version(): string {
    return this.keeper.version
  }

  get isLosing(): boolean {
    const { left, saved } = this.store.get()
    return left || isLeft(this.left) || (!this.sender.isShut && (!this.isQuiet || (saved !== 'saved' && this.members.leads)))
  }

  whole(): Omit<Content, 'version'> {
    const { board } = this.parts
    return { things: withLeft(board.all(), this.left), meta: board.meta }
  }

  bring(left: Left): void {
    if (!isLeft(left)) return
    this.leave([...left, ...this.left])
    this.restore()
  }

  rest(): Left {
    if (this.store.get().state === 'closed') return this.left
    this.parts.onEnd?.()
    return [...this.left, ...leftOf(this.parts.board, this.carrier.flying, this.refused.fresh)]
  }

  kept(): void {
    this.leave(NOTHING)
  }

  outside(version: string): void {
    if (this.isSettled && version !== this.keeper.version) void this.line.run(() => this.moved(version))
  }

  stop(): void {
    this.sender.isShut = true
    this.carrier.stop()
    this.keeper.stop()
    void this.live?.leave().catch(() => undefined)
    this.bell.ring()
  }

  private get isSeen(): boolean {
    return this.isSettled || this.isShown
  }

  private look(isCut: boolean): void {
    if (this.isSeen) this.isLate = false
    if (this.store.get().state !== 'closed') this.store.set({ state: isCut || this.isLate ? 'cut' : this.isSeen ? 'open' : 'opening' })
  }

  private handlers(): LiveHandlers {
    return {
      onSnapshot: ({ write, snapshot }) => {
        this.isGreeted = true
        this.rights(write)
        if (snapshot && snapshot.version > this.log.end) {
          this.log.start(snapshot)
          this.unsettle()
        }
        this.look(false)
        this.members.again()
        void this.settle()
        this.soon()
        this.keeper.again()
      },
      onOps: (ops) => ops.forEach((op) => this.take(entryOf(op))),
      onPresence: (members) => {
        this.members.take(members)
        this.bell.ring()
        this.keeper.plan()
      },
      onSignal: (from, data) => {
        if (data === 'full') this.members.leads && this.keeper.full()
        else if (data === 'moved') this.members.leads && void this.line.run(() => this.moved(null))
        else this.parts.onSignal(from, data)
      },
      onRights: (write) => this.rights(write),
      onClosed: (reason) => this.close(reason),
    }
  }

  private close(reason: Closed): void {
    if (this.store.get().state === 'closed') return
    const { board } = this.parts
    this.parts.onEnd?.()
    this.sender.isShut = true
    this.hold(reason === 'reverted' ? board.unsaved() : this.refused.fresh)
    this.members.writes = false
    this.store.set({ state: 'closed', closed: reason, writes: false })
    this.bell.ring()
  }

  private hold(unsaved: Changes = this.refused.fresh): void {
    const left = leftOf(this.parts.board, this.carrier.flying, unsaved)
    this.refused.clear()
    if (isLeft(left)) this.leave([...this.left, ...left])
  }

  private leave(left: Left): void {
    this.left = left
    this.store.set({ left: isLeft(left) })
  }

  private restore(): void {
    if (!isLeft(this.left) || !this.isSettled || !this.members.writes || this.sender.isShut) return
    for (const { batch, changes } of this.left) if (batch === '' || !this.log.has(batch)) put(this.parts.board, changes)
    this.leave(NOTHING)
    this.soon()
  }

  private rights(write: boolean): void {
    const { board } = this.parts
    if (!write) {
      this.parts.onEnd?.()
      this.hold()
      board.give()
    }
    this.members.writes = write
    this.store.set({ writes: write })
    this.members.now()
    this.restore()
  }

  private take(told: Entry): void {
    const entry = this.log.add(told)
    if (!entry) return
    if (this.isSettled) this.apply(entry)
    this.bell.ring()
  }

  private apply({ seq, batch, step }: Entry): void {
    const { board } = this.parts
    if (step?.kind === 'changes') board.arrive(seq, step.changes, batch === this.carrier.flying)
    if (step?.kind === 'meta') board.tune(step.patch, seq)
    if (step?.kind === 'mark') {
      board.marked(step.mark.upto)
      this.log.forget(step.mark.upto, step.mark.version)
      this.keeper.marked(step.mark)
    }
    if (step?.kind === 'begin') {
      this.unsettle()
      void this.settle()
      return
    }
    this.keeper.plan()
  }

  private unsettle(): void {
    this.isSettled = false
    this.members.ready = false
    this.members.tell()
  }

  private settle(): Promise<void> {
    return this.line.run(() => this.settler.settle())
  }

  private show({ things, meta }: Content): void {
    this.parts.board.begin(things, meta)
    this.isShown = true
    this.look(false)
  }

  private sit(at: number, { version, things, meta }: Content): void {
    const { board } = this.parts
    board.begin(things, meta)
    if (this.carrier.isBusy && this.log.has(this.carrier.flying)) board.drop()
    this.isSettled = true
    this.keeper.version = version
    for (const entry of this.log.since(at)) if (this.isSettled) this.apply(entry)
    this.members.ready = true
    this.members.now()
    this.look(false)
    this.restore()
    this.soon()
  }

  private async moved(version: string | null): Promise<void> {
    const isKnown = (newest: string) => this.sender.isShut || !this.isSettled || this.keeper.version === newest || this.log.anchor(newest) !== null
    if (version && (await this.bell.until(() => isKnown(version), this.times.known))) return
    if (!this.members.leads) {
      void this.live?.signal('moved').catch(() => undefined)
      if (!this.members.writes || (await this.bell.until(() => isKnown(version ?? ''), this.times.known * PATIENCE))) return
    }
    const newest = await this.parts.shelf.load().catch(() => null)
    if (!newest || (await this.bell.until(() => isKnown(newest.version), this.times.known))) return
    await this.settler.anew()
  }
}
