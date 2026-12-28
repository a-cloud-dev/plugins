import type { Json } from '@a-cloud/ui/protocol'
import { Ahead } from './ahead.ts'
import { Bell, Queue } from './bell.ts'
import { Courier, WAIT } from './courier.ts'
import { Due } from './due.ts'
import { elsewhere, WAIT_MS } from './elsewhere.ts'
import { Log, type Entry } from './log.ts'
import { Parting } from './parting.ts'
import type { Bytes, Desk, Handlers, Joining, Shelf, Told } from './roles.ts'
import { relocked, renewed, type Relocked, type Turn } from './relock.ts'
import { Roster, type Other } from './roster.ts'
import { Store } from './store.ts'

const BIG = 700_000
const TRIES = 6

export class Together {
  readonly store = new Store<{ on: boolean; others: readonly Other[] }>({ on: false, others: [] })
  private log = new Log()
  private bell = new Bell()
  private courier: Courier
  private ahead: Ahead
  readonly roster: Roster
  private seq = -1
  private due = new Due(() => this.isDue() && this.told.onWork())
  private sick = 0
  private stopped = false
  parting: Promise<Parting> | null = null
  private line = new Queue()

  constructor(
    private desk: Desk,
    private shelf: Shelf,
    private told: Told,
    private version: string,
    name: () => string,
    hidden: () => boolean = () => document.hidden,
  ) {
    this.courier = new Courier(this.log, this.bell, name, told.onCut)
    this.ahead = new Ahead(desk, this.courier, () => this.soon(() => this.flush()))
    this.roster = new Roster(() => this.courier.room, hidden, name())
  }

  get on(): boolean {
    return this.store.get().on
  }

  start(join: Joining): Promise<void> {
    return this.courier.enter(join, this.handlers(), () => this.roster.again())
  }

  changed(): void {
    if (this.on && this.roster.write) this.ahead.changed()
  }

  async save(): Promise<string> {
    for (let tries = 0; tries < TRIES && this.on; tries += 1) {
      const held = await this.line.run(() => this.hold()).catch(() => this.stop())
      if (!held) return this.stopped ? 'off' : 'saved'
      const { outcome, version } = await this.shelf.store(held.bytes, this.version)
      if (outcome === 'failed' || outcome === 'gone') return outcome
      if (version) {
        await this.line.run(() => this.file(version, held.upto)).catch(() => this.stop())
        return 'saved'
      }
      await this.moved()
    }
    if (this.parting) return (await this.parting).save()
    return this.on ? 'failed' : 'off'
  }

  relock(set: Turn, back: Turn): Promise<Relocked> {
    const room = { desk: this.desk, shelf: this.shelf, roster: this.roster, flushed: async () => this.on && (await this.flush()), version: () => this.version, stored: (version: string) => ((this.version = version), this.wholeMark()), whole: () => this.whole(), stop: () => this.stop() }
    return this.stopped ? Promise.resolve('off') : this.line.run(() => relocked(room, set, back)).catch(() => (this.stop(), 'failed'))
  }

  outside(version: string): void {
    void elsewhere({ bell: this.bell, roster: this.roster, courier: this.courier, told: this.told }, () => this.version === version, () => this.moved())
  }

  stop(isParted = false): void {
    if (this.stopped || (this.parting && !isParted)) return
    this.stopped = true
    this.store.set({ on: false, others: [] })
    this.courier.leave()
    this.bell.ring()
    if (!this.parting) void this.desk.run('room.end').catch(() => undefined)
    this.due.rest()
    if (this.due.isBehind) this.told.onWork()
  }

  private handlers(): Handlers {
    return {
      onSnapshot: ({ write, snapshot }) => {
        if (snapshot) this.log.begin(snapshot.version, snapshot.data)
        this.roster.write = write
        this.soon(() => this.settle())
      },
      onOps: (ops) => {
        this.log.take(ops)
        this.bell.ring()
        if (this.on) this.soon(() => this.settle())
      },
      onPresence: (members) => {
        this.roster.take(members)
        this.store.set({ others: this.roster.others() })
        this.bell.ring()
        this.roster.tell()
        if (this.isDue()) this.told.onWork()
        if (this.log.isLoose && this.roster.leads()) this.soon(async () => this.courier.trim(this.due.mark(this.version, this.seq)))
        if (this.seq < 0 && !this.roster.write && this.roster.isLed()) this.soon(() => this.settle())
      },
      onSignal: (_, data) => (data === WAIT ? this.courier.hush() : this.heard(data)),
      onRights: () => this.told.onStale(),
      onClosed: (reason) => (this.told.onShut(reason), reason === 'updated' && this.on ? this.part() : this.stop()),
    }
  }

  private part(): void {
    const isFirst = this.roster.leads()
    this.store.set({ on: false, others: [] })
    const applied = this.line.run(() => this.apply()).catch(() => undefined)
    this.parting = applied.then(() => new Parting(this.desk, this.shelf, this.bell, { version: this.version, isBehind: this.due.isBehind, isFirst }))
    void applied.then(() => this.stop(true))
  }

  private isDue(): boolean {
    return this.on && this.due.isBehind && (this.roster.leads() || (this.roster.write && this.due.isLate))
  }

  private soon(work: () => Promise<unknown>): void {
    this.line.run(async () => this.stopped || (await work())).catch(() => this.stop())
  }

  private until(done: () => boolean): Promise<boolean> {
    return this.bell.until(() => this.stopped || done(), WAIT_MS)
  }

  private async settle(): Promise<void> {
    if (this.seq >= 0 && !this.log.broken) return this.apply()
    if (this.seq >= 0) await this.renew(false)
    this.roster.ready = false
    await this.until(() => this.roster.sees())
    if (!this.roster.write && !this.roster.isLed() && !this.log.marked(this.version)) return
    for (let tries = 0; tries < TRIES && !this.stopped; tries += 1) {
      const mark = this.log.marked(this.version)
      if (mark) return this.sit(mark.upto)
      if (this.roster.begins()) {
        if ((await this.shelf.now()) !== this.version) await this.renew(false)
        const seq = await this.courier.mark({ v: this.version, upto: this.log.end, whole: true })
        if (seq === null) continue
        return this.sit(seq)
      }
      if (tries > 1) this.courier.signal('whole')
      await this.until(() => this.log.marked(this.version) !== null || this.roster.begins())
      if (!this.log.marked(this.version) && !this.roster.begins()) await this.renew(false)
    }
    this.stop()
  }

  private async sit(seq: number): Promise<void> {
    this.seq = this.due.begin(seq)
    this.log.broken = false
    this.roster.ready = true
    this.store.set({ on: true })
    await this.apply()
    this.roster.now()
    this.changed()
  }

  private async apply(): Promise<void> {
    const { end } = this.log
    for (const entry of this.log.after(this.seq)) {
      if (this.stopped || !(await this.follow(entry))) return
      this.seq = entry.seq
    }
    this.seq = Math.max(this.seq, end)
    this.sick = 0
    if (this.isDue()) this.told.onWork()
  }

  private async follow(entry: Entry): Promise<boolean> {
    if ('step' in entry) return this.take(entry.step, entry.seq)
    const { v, upto, whole } = entry.mark
    if (whole && v !== this.version) return this.lost()
    if (v !== this.version) await this.keep(v, upto)
    return true
  }

  private async take(step: string, seq: number): Promise<boolean> {
    try {
      await this.desk.run('room.take', JSON.parse(step) as Record<string, unknown>)
      this.due.stepped(seq)
      return true
    } catch (cause) {
      if (!(cause instanceof Error && cause.message.startsWith('clash'))) return this.lost()
      return this.stop(), this.told.onClash(), false
    }
  }

  private async keep(version: string, upto: number): Promise<void> {
    this.version = version
    this.due.kept(upto)
    this.shelf.known(version)
    await this.desk.run('room.stored')
  }

  private async lost(): Promise<boolean> {
    this.sick += 1
    if (this.sick > TRIES) this.stop()
    if (this.sick > 1) {
      this.courier.signal('whole')
      await this.until(() => false)
    }
    if (this.stopped) return false
    this.log.broken = true
    this.soon(() => this.settle())
    return false
  }

  private async renew(alone: boolean): Promise<void> {
    this.version = await renewed({ desk: this.desk, shelf: this.shelf, told: this.told }, alone)
  }

  private async flush(): Promise<boolean> {
    for (let tries = 0; tries < TRIES && this.on; tries += 1) {
      await this.apply()
      if (this.log.broken) return false
      const mine = await this.desk.run('room.mine')
      if (!mine) return true
      const text = JSON.stringify(mine)
      if (text.length > BIG) return this.whole()
      const seq = await this.courier.step(text, this.seq)
      if (seq === null) continue
      await this.desk.run('room.take', { own: true })
      this.seq = this.due.stepped(seq)
      return true
    }
    return false
  }

  private async hold(): Promise<{ bytes: Bytes; upto: number } | null> {
    if (!(await this.flush()) && this.on) this.changed()
    if (!this.isDue()) return null
    return { upto: this.seq, bytes: await this.desk.agreed(false) }
  }

  private async file(version: string, upto: number): Promise<void> {
    await this.keep(version, upto)
    while (this.on && (await this.courier.mark({ v: version, upto })) === null) continue
    await this.apply()
    this.courier.trim(this.due.mark(this.version, this.seq))
  }

  private async moved(): Promise<void> {
    const before = this.version
    const isNew = () => this.version !== before || (this.log.newest() ?? before) !== before
    if (await this.until(isNew)) return void (await this.line.run(() => this.apply()))
    await this.line.run(async () => {
      if (!this.on || isNew() || !this.roster.leads()) return
      await this.renew(true)
      if (this.version !== before && !(await this.wholeMark())) this.log.broken = true
      this.told.onWork()
    }).catch(() => this.stop())
  }

  private async wholeMark(): Promise<boolean> {
    const seq = await this.courier.mark({ v: this.version, upto: this.seq, whole: true }, this.seq)
    if (seq === null) return false
    this.shelf.known(this.version)
    this.seq = this.due.begin(seq)
    this.courier.trim(this.due.mark(this.version, this.seq))
    return true
  }

  private async whole(): Promise<boolean> {
    for (let tries = 0; tries < TRIES && this.on; tries += 1) {
      await this.apply()
      if (this.log.broken) return false
      const isMore = Boolean(await this.desk.run('room.mine'))
      const bytes = await this.desk.agreed(true)
      const { version } = await this.shelf.store(bytes, this.version)
      if (!version) {
        if (await this.until(() => (this.log.newest() ?? this.version) !== this.version)) continue
        await this.renew(true)
        return this.wholeMark()
      }
      this.version = version
      if (!(await this.wholeMark())) continue
      if (isMore) await this.desk.run('room.take', { own: true })
      await this.desk.renew(bytes, false)
      return true
    }
    return false
  }

  private heard(data: Json): void {
    if (this.roster.leads()) this.soon(() => (data === 'whole' ? this.whole() : Promise.resolve(void this.moved())))
  }
}
