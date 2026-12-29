import { libraryFrom, type Keys, type Made, type Opened, type Pairing, type Standing } from './keys.ts'
import { Post, Refused, type Ask, type Since } from './post.ts'
import { backsUp, begins, comesBack, isSaved, saves, takesBack } from './recovery.ts'
import { codeOf, keep, kept, shelfOn, type SurfaceStore } from './shelf.ts'
import { contentOf, Luggage } from './files.ts'
import { doubtIn, otherIn, rememberedIn } from './doubts.ts'
import { Memory, type Partner } from './memory.ts'
import { arrivalsKept } from './arrivals.ts'
import { LOST, OVER, START, type Event, type Hall, type State } from './state.ts'
import { forgetsKeys, forgetsWords, identityOf, ME, newDevice, SINCE } from './drawer.ts'
import { openedIn } from './opening.ts'

type Around = { store: SurfaceStore; ask: Ask; assets: string; label: string }

const HELPING_MS = 60_000
const TAKEN = 'refused401'
const AGAIN = new Set(['overtaken', 'removed', 'taken'])
const STORE = new Set(['full', 'emptied', 'damaged', 'unavailable', 'ended'])

export class SealedDesk {
  state = START
  private keys: Keys | null = null
  private post: Post
  private last: Promise<unknown> = Promise.resolve()
  private beside: Hall | null = null
  readonly memory: Memory
  readonly files: Luggage
  private paired = { id: '', at: 0 }
  private making: { by: Keys; hasBegun: boolean } | null = null
  private readonly heard = new Set<() => void>()

  constructor(
    private readonly around: Around,
    private readonly me: string,
  ) {
    this.post = new Post(around.ask, '', around.label)
    this.files = new Luggage(around.assets)
    this.memory = new Memory(around.store)
  }

  listen = (told: () => void): (() => void) => {
    this.heard.add(told)
    return () => void this.heard.delete(told)
  }

  private tell(change: Partial<State>): void {
    this.state = { ...this.state, ...change }
    for (const told of this.heard) told()
  }

  private inTurn<Value>(work: (keys: Keys) => Promise<Value>, isSending = false): Promise<Value> {
    const next = this.last.then(() => this.around.store.lock('desk', () => this.steady(work, isSending)))
    this.last = next.catch(() => undefined)
    return next
  }

  private async steady<Value>(work: (keys: Keys) => Promise<Value>, isSending: boolean): Promise<Value> {
    try {
      return await work(await this.opened())
    } catch (error) {
      const code = codeOf(error)
      if (STORE.has(code) || AGAIN.has(code)) this.keys = null
      const goesOn = code === 'full' ? await this.makesRoom() : AGAIN.has(code)
      if (!goesOn) throw error
      if (code === 'removed' || code === 'taken') await forgetsKeys(this.around.store, this.state.device)
      const keys = await this.opened()
      if (code !== 'overtaken' && code !== 'full' && isSending) throw new Refused('stranger')
      return await work(keys)
    }
  }

  private async opened(): Promise<Keys> {
    if (this.keys) return this.keys
    const { store, assets, ask, label } = this.around
    const library = await libraryFrom(assets)
    const device = (await kept<string>(store, ME)) ?? newDevice()
    await keep(store, ME, device)
    this.post = new Post(ask, device, label)
    this.tell({ device })
    this.keys = await library.Keys.open(shelfOn(store), this.me, device)
    await this.looks(this.keys)
    await this.settles(this.keys)
    return this.keys
  }

  private async looks(keys: Keys): Promise<void> {
    const { store } = this.around
    const news = await this.post.news((await kept<Since>(store, SINCE)) ?? { taken: 0, rings: {} })
    const { toDevice, changed, left, counts, unused, taken, rings } = news
    if (toDevice.length > 0 && changed.length > 0) {
      await keys.hears(JSON.stringify({ toDevice: [], deviceLists: { changed, left }, counts, unused }))
      await this.post.rests(keys)
    }
    await keys.hears(JSON.stringify({ toDevice, deviceLists: { changed, left }, counts, unused }))
    await keep(store, SINCE, { taken, rings })
    if (toDevice.length > 0) this.tell({ heard: this.state.heard + 1 })
    await this.post.sends(keys, await keys.goesOn())
    await this.post.rests(keys)
  }

  private async settles(keys: Keys): Promise<void> {
    await keys.knows([this.me])
    await this.post.rests(keys)
    if (!(await keys.isSigned())) {
      if ((await identityOf(keys, this.me)) !== null || (await this.memory.own()) !== null) return this.tell({ stage: 'stranger', why: '' })
      await this.post.sends(keys, await keys.signs()).catch((error: unknown) => {
        throw codeOf(error) === TAKEN ? new Refused('taken') : error
      })
      await this.post.rests(keys)
      await this.isMe(keys, false)
    }
    const own = await this.memory.own()
    const isSame = own !== null && own.identity === (await identityOf(keys, this.me))
    if (!isSame) await this.isMe(keys, true)
    this.tell({ stage: 'ready', why: '', isSaved: (!isSame || own.isSaved) && (await isSaved(this.post, this.me)) })
  }

  private async isMe(keys: Keys, isSaved: boolean): Promise<void> {
    await this.memory.isMe({ identity: (await identityOf(keys, this.me)) ?? '', isSaved })
  }

  private async meets(keys: Keys): Promise<void> {
    const pairings: Pairing[] = JSON.parse(keys.pairings())
    const pairing = pairings.findLast((one) => one.stage !== 'ended') ?? null
    if (pairing?.stage === 'done' && pairing.id !== this.paired.id) this.paired = { id: pairing.id, at: Date.now() }
    this.tell({ pairing: pairing?.stage === 'done' && this.state.stage === 'ready' ? null : pairing })
    if (this.state.stage !== 'stranger' || pairing?.stage !== 'done') return
    if (await keys.missesSecrets()) await this.post.rests(keys)
    if (!(await keys.isSigned()) || !(await keys.wasGivenBackup())) return
    await takesBack(this.post, keys)
    await this.settles(keys)
    await forgetsWords(this.around.store)
    this.tell({ pairing: null, heard: this.state.heard + 1 })
  }

  get isWaitedFor(): boolean {
    return this.state.pairing !== null || this.state.stage === 'stranger' || Date.now() - this.paired.at < HELPING_MS
  }

  private async makesRoom(): Promise<boolean> {
    return (await forgetsWords(this.around.store).catch(() => 0)) > 0
  }

  async startsOver(): Promise<void> {
    const { store } = this.around
    const isLost = this.state.why === 'damaged' || (await store.get([ME]).then(() => false, (error: unknown) => LOST.has(codeOf(error))))
    if (isLost) {
      await store.clear()
      await this.memory.isMe({ identity: '', isSaved: false })
    }
    this.keys = null
    await this.begin()
  }

  async beforeSignOut(told: { saved: string; unsaved: string }): Promise<void> {
    const { stage, isSaved } = this.state
    if (stage === 'ready' || stage === 'stranger') await this.around.store.beforeSignOut(stage === 'ready' && !isSaved ? told.unsaved : told.saved)
  }

  async isKnown(): Promise<boolean> {
    return (await kept<string>(this.around.store, ME)) !== null
  }

  async begin(): Promise<void> {
    try {
      await this.inTurn((keys) => this.meets(keys))
    } catch (error) {
      this.tell({ stage: 'broken', why: codeOf(error) })
    }
  }

  async refresh(): Promise<void> {
    if (this.state.why === OVER || this.state.why === 'damaged') return
    if (this.state.stage === 'broken') return this.begin()
    await this.inTurn(async (keys) => {
      await this.looks(keys)
      await this.meets(keys)
      if (this.beside) await this.asksAfter(keys, this.beside)
    }).catch((error: unknown) => {
      if (codeOf(error) !== 'offline') this.tell({ stage: 'broken', why: codeOf(error) })
    })
  }

  private async asksAfter(keys: Keys, hall: Hall): Promise<void> {
    const doubt = await doubtIn(this.memory, hall)
    this.tell({ doubt, asked: hall.room })
    if (doubt) return
    const people = hall.people.map((one) => one.person)
    await keys.knows(people)
    await this.post.rests(keys)
    const all = await rememberedIn(this.memory, this.me, JSON.parse(await keys.standing(people)), hall.people)
    const other = otherIn(hall)
    if (other) await this.memory.binds(hall.room, other)
    this.tell({ people: all, arrivals: await arrivalsKept(this.around.store, all) })
  }

  enters(hall: Hall): Promise<void> {
    return this.inTurn(async (keys) => {
      this.beside = hall
      if (this.state.asked !== hall.room) this.tell({ doubt: null, asked: '', people: [] })
      await this.asksAfter(keys, hall)
    })
  }

  means(hall: Hall, now: Partner): Promise<void> {
    return this.inTurn(async (keys) => {
      await this.memory.binds(hall.room, now)
      await this.asksAfter(keys, hall)
    })
  }

  says(hall: Hall, content: object, key: string): Promise<string> {
    const [room, people] = [hall.room, hall.people.map((one) => one.person)]
    return this.inTurn(async (keys) => {
      if (this.state.stage !== 'ready') throw new Refused('stranger')
      await this.looks(keys)
      await this.asksAfter(keys, hall)
      if (this.state.doubt) throw new Refused('otherPerson')
      if (this.state.people.some((one) => one.isOther)) throw new Refused('otherIdentity')
      const isPrepared = await this.post.untilNone(() => keys.prepares(room, people).then((told) => this.post.sends(keys, told)))
      if (!isPrepared) throw new Refused('library')
      const sealed: unknown = JSON.parse(await keys.seals(room, people, 'm.room.message', JSON.stringify(content)))
      const { event_id } = await this.post.wants<{ event_id: string }>('PUT', `rooms/${room}/send/m.room.encrypted/${key}`, sealed)
      await this.savesMore(keys)
      return event_id
    }, true)
  }

  async givesFile(hall: Hall, id: string, key: string): Promise<string> {
    return this.says(hall, contentOf(await this.files.brings(this.post, id)), key)
  }

  private async savesMore(keys: Keys): Promise<void> {
    if (this.state.isSaved) await backsUp(this.post, keys).catch(() => undefined)
  }

  opens(room: string, events: Event[]): Promise<Map<string, Opened | string>> {
    return this.inTurn(async (keys) => {
      return openedIn(keys, this.around.store, room, events).finally(() => this.savesMore(keys))
    })
  }

  accepts({ person, identity }: Standing, hall: Hall): Promise<void> {
    return this.inTurn(async (keys) => {
      if (identity === null) return
      await keys.accepts(person)
      await this.memory.trusts(person, { identity, name: hall.people.find((one) => one.person === person)?.name ?? '' })
      await this.asksAfter(keys, hall)
    })
  }

  makesRecovery(): Promise<Made> {
    return this.inTurn(async (keys): Promise<Made> => {
      const made: Made = JSON.parse(await keys.makesRecovery())
      this.making = { by: keys, hasBegun: false }
      return made
    })
  }

  savesRecovery(made: Made): Promise<void> {
    return this.inTurn(async (keys) => {
      const { making } = this
      if (making === null || (!making.hasBegun && making.by !== keys)) throw new Refused('voidKey')
      if (!making.hasBegun) await begins(this.post, keys, made)
      making.hasBegun = true
      await saves(this.post, keys, this.me, made)
      await this.isMe(keys, true)
      this.tell({ isSaved: true })
    })
  }

  comesBack(typed: string): Promise<void> {
    return this.inTurn(async (keys) => {
      await comesBack(this.post, keys, this.me, typed)
      await this.isMe(keys, true)
      await this.settles(keys)
      await forgetsWords(this.around.store)
      this.tell({ heard: this.state.heard + 1 })
    })
  }

  pairs(how: (keys: Keys) => Promise<string>): Promise<void> {
    return this.inTurn(async (keys) => {
      await this.post.sends(keys, await how(keys))
      await this.meets(keys)
    })
  }

  beginsAnew(): Promise<void> {
    return this.inTurn(async () => {
      const { ok } = await this.around.ask('/sealed/anew', {})
      if (!ok) throw new Refused('offline')
      this.keys = null
      await forgetsKeys(this.around.store, this.state.device)
      await this.memory.isMe(null)
      await this.opened()
    })
  }
}
