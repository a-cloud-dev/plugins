import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Cloud, Person, decoded, lockOf } from './people.ts'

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

const protect = async (person: Person | undefined, lock: string | null) => {
  const done = person?.protect(lock)
  await later(3000)
  return done
}

test('who is alone in the file protects it, with every word written until then', async () => {
  const { cloud, people } = await together('ada')
  people[0]?.write('secret')
  expect(await protect(people[0], 'key')).toBe('saved')
  expect(lockOf(cloud.file.bytes)).toBe('key')
  expect(inFile(cloud)).toEqual(['secret', 'start'])
  people[0]?.write('more')
  await agree(cloud, people)
  expect(lockOf(cloud.file.bytes)).toBe('key')
  expect(await protect(people[0], null)).toBe('saved')
  expect(lockOf(cloud.file.bytes)).toBe(null)
})

test('a file others have open is not protected behind their backs, also not from a second window', async () => {
  for (const other of ['ben', 'ada']) {
    const { cloud, people } = await together('ada', other)
    expect(await protect(people[0], 'key')).toBe('others')
    expect(people[0]?.lock).toBe(null)
    expect(lockOf(cloud.file.bytes)).toBe(null)
  }
})

test('who was cut off while the file was protected never writes it back without the password', async () => {
  const { cloud, people } = await together('ada', 'ben')
  cloud.offline.add('ben')
  people[1]?.write('late')
  cloud.vanish('ben')
  await later(1000)
  expect(await protect(people[0], 'key')).toBe('saved')
  cloud.back('ben')
  await later(20_000)
  void people[1]?.live.save()
  await later(20_000)
  expect(people[1]?.shutOut).toBe(1)
  expect(people[1]?.words).toContain('late')
  expect(lockOf(cloud.file.bytes)).toBe('key')
})

test('who comes in the moment the file is protected is shut out, not let write it open', async () => {
  const { cloud, people } = await together('ada')
  const ben = new Person(cloud, 'ben')
  const done = people[0]?.protect('key')
  ben.come()
  await later(20_000)
  expect(await done).toBe('saved')
  ben.write('open')
  void ben.live.save()
  await later(20_000)
  expect(ben.shutOut).toBe(1)
  expect(lockOf(cloud.file.bytes)).toBe('key')
})

test('when the protected file cannot be stored, the old state stays', async () => {
  const { cloud, people } = await together('ada')
  cloud.put(['start', 'elsewhere'])
  expect(await protect(people[0], 'key')).toBe('failed')
  expect(people[0]?.lock).toBe(null)
  people[0]?.write('more')
  await agree(cloud, people)
  expect(lockOf(cloud.file.bytes)).toBe(null)
})

const TURNS = [
  ['setting', null, 'key'],
  ['removing', 'key', null],
] as const

async function alone(before: string | null): Promise<{ cloud: Cloud; ada: Person }> {
  const { cloud, people } = await together('ada')
  const [ada] = people as [Person]
  if (before !== null) expect(await protect(ada, before)).toBe('saved')
  return { cloud, ada }
}

test.each(TURNS)('%s a password: when the file cannot be written, the old one stays in the engine too', async (_, before, after) => {
  for (const step of ['set', 'agreed']) {
    const { cloud, ada } = await alone(before)
    ada.fails.add(step)
    expect(await protect(ada, after)).toBe('failed')
    ada.fails.clear()
    expect(ada.lock).toBe(before)
    ada.write('more')
    await agree(cloud, [ada])
    expect(lockOf(cloud.file.bytes)).toBe(before)
  }
})

test.each(TURNS)('%s a password: once the file is stored the answer is saved, whatever the room does then', async (_, before, after) => {
  const { cloud, ada } = await alone(before)
  ada.fails.add('renew')
  expect(await protect(ada, after)).toBe('saved')
  expect(ada.lock).toBe(after)
  expect(lockOf(cloud.file.bytes)).toBe(after)
  expect(ada.live.on).toBe(false)
})

test.each(TURNS)('%s a password: an engine that cannot go back to the old one stores nothing more', async (_, before, after) => {
  const { cloud, ada } = await alone(before)
  ada.fails.add('agreed').add('back')
  expect(await protect(ada, after)).toBe('stuck')
  ada.fails.clear()
  ada.write('more')
  void ada.live.save()
  await later(20_000)
  expect(ada.live.on).toBe(false)
  expect(lockOf(cloud.file.bytes)).toBe(before)
  expect(inFile(cloud)).toEqual(['start'])
})
