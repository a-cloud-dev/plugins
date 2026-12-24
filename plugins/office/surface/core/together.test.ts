import type { LiveHandlers, LiveOperation, LiveRoom } from '@a-cloud/ui/surface'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Bytes, Desk, Shelf } from './roles.ts'
import { Together } from './together.ts'

type Seat = { id: string; handlers: LiveHandlers; state: string | null; name: string }

const coded = (words: readonly string[]) => new TextEncoder().encode(JSON.stringify(words)) as Bytes
const decoded = (bytes: Bytes) => JSON.parse(new TextDecoder().decode(bytes)) as string[]

class Cloud {
  ops: LiveOperation[] = []
  end = 0
  kept: { version: number; data: string } | null = null
  file = { version: 'v0', bytes: coded(['start']) }
  saves = 0
  offline = new Set<string>()
  deaf = 0
  private seats: Seat[] = []
  private next = 0

  put(words: readonly string[]): string {
    this.file = { version: `v${++this.next}`, bytes: coded(words) }
    return this.file.version
  }

  join(name: string, handlers: LiveHandlers): Promise<LiveRoom> {
    const seat: Seat = { id: `s${++this.next}`, handlers, state: null, name }
    if (this.deaf-- > 0) return Promise.resolve(this.silent())
    this.seats.push(seat)
    setTimeout(() => {
      handlers.onSnapshot?.({ version: this.end, write: true, snapshot: this.kept })
      const missed = this.ops.filter(({ seq }) => seq > (this.kept?.version ?? 0))
      if (missed.length > 0) handlers.onOps?.(missed)
      this.roll()
    }, 5)
    return Promise.resolve({
      send: async (texts, { after, batch = '' }) => {
        await new Promise((go) => setTimeout(go, 10))
        if (this.offline.has(name)) throw new Error('offline')
        const known = this.ops.findLast((op) => op.batch === batch)
        if (known) return { outcome: 'stored', version: known.seq, batch }
        if (after !== this.end) return { outcome: 'behind', version: this.end, batch }
        const added = texts.map((data) => ({ seq: ++this.end, by: name, batch, data }))
        this.ops.push(...added)
        this.seats.forEach((other) => setTimeout(() => this.seats.includes(other) && other.handlers.onOps?.(added), 7))
        return { outcome: 'stored', version: this.end, batch }
      },
      presence: async (state) => {
        seat.state = JSON.stringify(state)
        this.roll()
      },
      signal: async (data) => this.seats.forEach((other) => other !== seat && setTimeout(() => other.handlers.onSignal?.(seat.id, data), 5)),
      snapshot: async (version, data) => {
        this.ops = this.ops.filter(({ seq }) => seq > (this.kept?.version ?? 0))
        this.kept = { version, data }
      },
      leave: async () => {
        this.seats = this.seats.filter((other) => other !== seat)
        this.roll()
      },
    })
  }

  private silent(): LiveRoom {
    const never = () => new Promise<never>(() => undefined)
    return { send: never, presence: never, signal: never, snapshot: never, leave: never }
  }

  private roll(): void {
    const members = this.seats.map(({ id, name, state }) => ({ member: id, person: name, name, state }))
    this.seats.forEach(({ handlers }) => setTimeout(() => handlers.onPresence?.(members), 3))
  }
}

type Step = { more: string[]; less: string[] }

class Person {
  words: string[] = []
  clashes = 0
  live: Together
  private agreed: string[]
  private sent: string[] | null = null
  private filed: string[]

  constructor(
    readonly cloud: Cloud,
    readonly name: string,
  ) {
    const { version, bytes } = cloud.file
    this.words = this.agreed = this.filed = decoded(bytes)
    let count = 0
    const told = { onWork: () => undefined, onClash: () => void (this.clashes += 1), onStale: () => undefined }
    this.live = new Together(this.desk(), this.shelf(), told, version, () => `${name}${++count}`, () => false)
  }

  come(): this {
    void this.live.start((handlers) => this.cloud.join(this.name, handlers))
    return this
  }

  write(...words: string[]): void {
    this.words = [...this.words, ...words]
    this.live.changed()
  }

  private diff(old: readonly string[], now: readonly string[]): Step | null {
    const step = { more: now.filter((word) => !old.includes(word)), less: old.filter((word) => !now.includes(word)) }
    return step.more.length + step.less.length > 0 ? step : null
  }

  private apply(old: readonly string[], step: Step | null): string[] {
    return step ? [...old.filter((word) => !step.less.includes(word)), ...step.more.filter((word) => !old.includes(word))].sort() : [...old]
  }

  private desk(): Desk {
    const run: Desk['run'] = async (id, params = {}) => {
      if (id === 'room.mine') {
        const step = this.diff(this.agreed, this.words)
        this.sent = step ? this.words : null
        return step && { step, mark: String(this.apply(this.agreed, step)) }
      }
      if (id === 'room.stored') this.filed = this.agreed
      if (id !== 'room.take') return null
      if (params['own']) return void (this.agreed = [...(this.sent ?? this.agreed)].sort())
      const step = params['step'] as Step
      const after = this.apply(this.agreed, step)
      if (String(after) !== params['mark']) throw new Error('apart')
      this.words = this.apply(after, this.diff(this.agreed, this.words))
      this.agreed = after
      return null
    }
    const renew: Desk['renew'] = async (bytes, alone) => {
      const read = decoded(bytes)
      this.words = this.apply(read, this.diff(alone ? this.filed : this.agreed, this.words))
      this.agreed = this.filed = read
    }
    return { run, renew, agreed: async (sent) => coded(sent && this.sent ? this.sent : this.agreed) }
  }

  private shelf(): Shelf {
    return {
      store: async (bytes, version) => {
        await new Promise((go) => setTimeout(go, 40))
        if (version !== this.cloud.file.version) return { outcome: 'conflict', version: null }
        this.cloud.saves += 1
        return { outcome: 'saved', version: this.cloud.put(decoded(bytes)) }
      },
      now: async () => this.cloud.file.version,
      fresh: async () => ({ ...this.cloud.file }),
      known: () => undefined,
    }
  }
}

const later = (ms: number) => vi.advanceTimersByTimeAsync(ms)
const inFile = (cloud: Cloud) => decoded(cloud.file.bytes).toSorted()

async function together(...names: string[]): Promise<{ cloud: Cloud; people: Person[] }> {
  const cloud = new Cloud()
  const people: Person[] = []
  for (const name of names) {
    people.push(new Person(cloud, name).come())
    await later(500)
  }
  await later(4000)
  return { cloud, people }
}

async function agree(cloud: Cloud, people: readonly Person[]): Promise<string[]> {
  await later(3000)
  const saving = Promise.all(people.map(({ live }) => live.save()))
  await later(20_000)
  expect((await saving).every((outcome) => outcome === 'saved')).toBe(true)
  await later(1000)
  const [first] = people
  people.forEach(({ words }) => expect(words.toSorted()).toEqual(first?.words.toSorted()))
  expect(inFile(cloud)).toEqual(first?.words.toSorted())
  return inFile(cloud)
}

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('what three people write at once is with everyone and in the file, saved by one of them', async () => {
  const { cloud, people } = await together('ada', 'ben', 'cem')
  expect(people.every(({ live }) => live.on)).toBe(true)
  expect(people[0]?.live.store.get().others.map(({ name }) => name).sort()).toEqual(['ben', 'cem'])
  for (let round = 0; round < 20; round += 1) {
    people.forEach((person, at) => (round + at) % 3 < 2 && person.write(`${person.name}${round}`))
    await later(137 * (round % 5))
  }
  const saves = cloud.saves
  const words = await agree(cloud, people)
  expect(words.filter((word) => word.startsWith('ada')).length).toBe(14)
  expect(words.length).toBe(1 + 14 + 13 + 13)
  expect(cloud.saves - saves).toBe(1)
})

test('who comes later gets what is not in the file yet', async () => {
  const { cloud, people } = await together('ada')
  people[0]?.write('unsaved')
  await later(1000)
  expect(inFile(cloud)).toEqual(['start'])
  const ben = new Person(cloud, 'ben').come()
  await later(4000)
  expect(ben.words).toContain('unsaved')
  await agree(cloud, [...people, ben])
})

test('when the one who saves leaves, another takes over and nothing is lost', async () => {
  const { cloud, people } = await together('ada', 'ben')
  people[0]?.write('last words')
  await later(1000)
  people[0]?.live.stop()
  await later(1000)
  const rest = people.slice(1)
  rest[0]?.write('more')
  expect(await agree(cloud, rest)).toEqual(['last words', 'more', 'start'])
})

test('a window that crashed leaves its words in the room for the next one', async () => {
  const { cloud, people } = await together('ada')
  people[0]?.write('kept')
  await later(1000)
  people[0]?.live.stop()
  await later(1000)
  const back = new Person(cloud, 'ada').come()
  await later(4000)
  expect(await agree(cloud, [back])).toEqual(['kept', 'start'])
})

test('a file saved by another program comes to everyone and keeps what they wrote', async () => {
  const { cloud, people } = await together('ada', 'ben')
  people[1]?.write('agreed')
  await later(1000)
  cloud.put(['start', 'outside'])
  people[0]?.write('mine')
  expect(await agree(cloud, people)).toEqual(['agreed', 'mine', 'outside', 'start'])
})

test('a big change goes through the file', async () => {
  const { cloud, people } = await together('ada', 'ben')
  const picture = 'p'.repeat(900_000)
  people[1]?.write(picture)
  people[0]?.write('beside')
  expect(await agree(cloud, people)).toEqual(['beside', picture, 'start'].sort())
  expect(cloud.ops.every(({ data }) => data.length < 64_000)).toBe(true)
})

test('a lost connection holds the words back and sends them once', async () => {
  const { cloud, people } = await together('ada', 'ben')
  cloud.offline.add('ben')
  people[1]?.write('from the train')
  await later(9000)
  people[0]?.write('meanwhile')
  await later(3000)
  expect(people[1]?.words).toContain('from the train')
  cloud.offline.clear()
  expect(await agree(cloud, people)).toEqual(['from the train', 'meanwhile', 'start'])
})

test('a long day keeps the room small', async () => {
  const { cloud, people } = await together('ada', 'ben')
  for (let at = 0; at < 260; at += 1) {
    people[at % 2]?.write(`word${at}`)
    await later(700)
    if (at % 5 === 0) people.forEach(({ live }) => void live.save())
  }
  await agree(cloud, people)
  expect(cloud.ops.length).toBeLessThan(260)
  const late = new Person(cloud, 'cem').come()
  await later(5000)
  expect(await agree(cloud, [...people, late])).toHaveLength(261)
})

test('a join that nobody answered is asked again', async () => {
  const cloud = new Cloud()
  cloud.deaf = 2
  const ada = new Person(cloud, 'ada')
  ada.come()
  await later(16_000)
  expect(ada.live.on).toBe(true)
  ada.write('heard')
  expect(await agree(cloud, [ada])).toEqual(['heard', 'start'])
})
