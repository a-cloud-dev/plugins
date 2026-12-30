import type { MessageView } from '../../page/generated.ts'
import { eventsOf, readable, type Mark, type Read } from './content.ts'
import type { SealedDesk } from './desk.ts'
import type { Hall } from './state.ts'
import { Refused, type Ask } from './post.ts'
import { keep, kept, wordsOn, type SurfaceStore } from './shelf.ts'
import { EMPTY } from './tidings.ts'
import { isIn, WordIndex, type Reach, type Told } from './words.ts'

export const SOUGHT = 'sealed-search'

type Sent = Pick<MessageView, 'id' | 'person' | 'cursor' | 'at' | 'change'> & { sealed: string }
type Step = { messages: Sent[]; before: string | null }
export type Found = { id: string; person: string; at: string; text: string; mark: Mark | null }

const MOST = 50
const topAt = (room: string): string => `words/top/${room}`
const changedAt = (room: string): string => `words/changed/${room}`

export class Finder {
  private constructor(
    private readonly index: WordIndex,
    private readonly store: SurfaceStore,
    private readonly desk: SealedDesk,
    private readonly ask: Ask,
    private readonly hall: Hall,
    private readonly room: string,
  ) {}

  static async open({ store, desk, ask, hall, room }: { store: SurfaceStore; desk: SealedDesk; ask: Ask; hall: Hall; room: string }): Promise<Finder> {
    const finder = new Finder(await WordIndex.open(wordsOn(store)), store, desk, ask, hall, room)
    await finder.catchesUp()
    return finder
  }

  get reach(): Reach | undefined {
    return this.index.reachOf(this.room)
  }

  private async wants(path: string, input: object): Promise<Step> {
    const { ok, value } = await this.ask(path, { room: this.room, ...input })
    if (!ok) throw new Refused('offline')
    return JSON.parse(JSON.stringify(value))
  }

  private async read(sent: Sent[]): Promise<Pick<Read, 'messages' | 'marks'>> {
    const messages = sent.map((one): MessageView => ({ ...EMPTY, ...one, room: this.room, kind: 'encrypted', name: '' }))
    const opened = await this.desk.opens(this.hall.room, messages.flatMap((message) => eventsOf(message, this.hall.room)))
    const byId = new Map([...opened].map(([event, one]) => [event.slice(1), one]))
    const { messages: shown, marks, stale } = readable(messages, byId)
    const told = shown.flatMap((message) => (message.kind === 'encrypted' || stale.has(message.id) ? [] : [{ ...message, text: [message.file?.name, message.text].filter(Boolean).join(' ') }]))
    return { messages: told, marks }
  }

  private async tells(sent: Sent[]): Promise<Pick<Read, 'messages' | 'marks'>> {
    const { messages: read, marks } = await this.read(sent)
    for (const { cursor } of sent) if (!read.some((one) => one.cursor === cursor)) this.index.forget({ room: this.room, position: cursor })
    this.index.add(read.map(({ cursor, at, text }): Told => ({ room: this.room, position: cursor, at: Date.parse(at), text })))
    return { messages: read, marks }
  }

  private async takes({ messages, before }: Step, floor: number): Promise<boolean> {
    const fresh = messages.filter((one) => one.cursor > floor)
    await this.tells(fresh)
    const known = this.reach
    const [first] = fresh
    const isLower = first !== undefined && (known === undefined || first.cursor < known.position)
    if (isLower || (floor === 0 && before === null)) {
      this.index.reached({ room: this.room, position: before === null ? 0 : Number(before), at: first ? Date.parse(first.at) : (known?.at ?? Date.now()), complete: before === null })
    }
    return before !== null && fresh.length === messages.length
  }

  private async takesChanges(): Promise<number> {
    let after = (await kept<number>(this.store, changedAt(this.room))) ?? 0
    for (;;) {
      const { messages, before } = await this.wants('/sealed/changed', { after })
      await this.tells(messages)
      after = Math.max(after, Number(before ?? 0), ...messages.map((one) => one.change?.cursor ?? 0))
      if (before === null) return after
    }
  }

  private async catchesUp(): Promise<void> {
    const top = (await kept<number>(this.store, topAt(this.room))) ?? 0
    let step = await this.wants('/sealed/back', { before: null })
    const newest = step.messages.at(-1)?.cursor ?? top
    while ((await this.takes(step, top)) && top > 0) step = await this.wants('/sealed/back', { before: step.before })
    const changed = await this.takesChanges()
    await this.index.save()
    await keep(this.store, topAt(this.room), newest)
    await keep(this.store, changedAt(this.room), changed)
  }

  async goesBack(): Promise<void> {
    const { reach } = this
    if (!reach || reach.complete) return
    await this.takes(await this.wants('/sealed/back', { before: String(reach.position) }), 0)
    await this.index.save()
  }

  private async takesPlaces(places: number[]): Promise<Sent[]> {
    const { messages, before } = await this.wants('/sealed/found', { places })
    const left = before === null ? [] : places.filter((place) => place > Number(before))
    return left.length === 0 ? messages : [...messages, ...(await this.takesPlaces(left))]
  }

  async finds(query: string): Promise<Found[]> {
    const places = this.index.find(query, this.room).slice(0, MOST)
    if (places.length === 0) return []
    const messages = await this.takesPlaces(places.map((place) => place.position))
    for (const { position } of places) if (!messages.some((one) => one.cursor === position)) this.index.forget({ room: this.room, position })
    const told = await this.tells(messages)
    const read = told.messages.filter((one) => isIn(one.text, query))
    await this.index.save()
    return read.sort((one, other) => other.cursor - one.cursor).map(({ id, person, at, text }) => ({ id, person, at, text, mark: told.marks.get(id) ?? null }))
  }
}
