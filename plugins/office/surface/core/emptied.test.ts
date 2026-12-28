import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Cloud, Person, decoded } from './people.ts'

const SECRET = 'cutaway'

const later = (ms: number) => vi.advanceTimersByTimeAsync(ms)

const saved = async (...people: readonly Person[]) => {
  const saving = Promise.all(people.map(({ live }) => live.save()))
  await later(6000)
  expect(await saving).toEqual(people.map(() => 'saved'))
}

const left = (cloud: Cloud): string => {
  cloud.nextDay()
  return JSON.stringify([cloud.ops.filter(({ data }) => data.includes('"t":"step"')), cloud.kept])
}

async function come(cloud: Cloud, ...names: string[]): Promise<Person[]> {
  const people: Person[] = []
  for (const name of names) {
    people.push(new Person(cloud, name).come())
    await later(500)
  }
  await later(4000)
  return people
}

async function written(cloud: Cloud, ...names: string[]): Promise<Person[]> {
  const people = await come(cloud, ...names)
  people[0]?.write(SECRET)
  await later(1000)
  expect(JSON.stringify(cloud.ops)).toContain(SECRET)
  return people
}

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('what one person deleted last is nowhere in the room once it is saved', async () => {
  const cloud = new Cloud()
  const [ada] = await written(cloud, 'ada')
  ada?.unwrite(SECRET)
  await later(1000)
  await saved(ada as Person)
  ada?.live.stop()
  expect(decoded(cloud.file.bytes)).toEqual(['start'])
  expect(left(cloud)).toBe(JSON.stringify([[], cloud.kept]))
  expect(left(cloud)).not.toContain(SECRET)
})

test('two people who close in the same second after a save leave no step behind', async () => {
  const cloud = new Cloud()
  const people = await written(cloud, 'ada', 'ben')
  await saved(...people)
  people.forEach(({ live }) => live.stop())
  expect(left(cloud)).not.toContain('step')
})

test('a big change that went through the file leaves no step behind', async () => {
  const cloud = new Cloud()
  const people = await written(cloud, 'ada', 'ben')
  people[1]?.write('p'.repeat(900_000))
  await later(8000)
  people.forEach(({ live }) => live.stop())
  expect(left(cloud)).not.toContain('step')
})

test('a window that died before the file was saved is made up for by the next one', async () => {
  const cloud = new Cloud()
  const [ada] = await written(cloud, 'ada')
  ada?.live.stop()
  expect(left(cloud)).toContain(SECRET)
  const [ben] = await come(cloud, 'ben')
  await saved(ben as Person)
  ben?.live.stop()
  expect(decoded(cloud.file.bytes)).toEqual([SECRET, 'start'])
  expect(left(cloud)).not.toContain('step')
})

test('a window that died after the save is made up for as soon as the file is opened', async () => {
  const cloud = new Cloud()
  const [ada] = await written(cloud, 'ada')
  cloud.isFull = true
  await saved(ada as Person)
  ada?.live.stop()
  cloud.isFull = false
  expect(left(cloud)).toContain(SECRET)
  await come(cloud, 'ben')
  expect(left(cloud)).not.toContain('step')
})

test('a file that is only opened and read keeps nothing', async () => {
  const cloud = new Cloud()
  const [ada] = await come(cloud, 'ada')
  ada?.live.stop()
  await come(cloud, 'ben')
  expect(cloud.snapshots).toBe(0)
})

test('who was away while the room was emptied keeps every word, sent or not', async () => {
  const cloud = new Cloud()
  const people = await come(cloud, 'ada', 'ben')
  const [ada, ben] = people
  ben?.write('sent')
  await later(400)
  cloud.offline.add('ben')
  ben?.write('unsent')
  for (const word of ['one', 'two', 'three']) {
    ada?.write(word)
    await later(1000)
    void ada?.live.save()
    await later(16_000)
  }
  expect(decoded(cloud.file.bytes)).toContain('three')
  cloud.back('ben')
  await later(9000)
  await saved(...people)
  const all = ['one', 'sent', 'start', 'three', 'two', 'unsent']
  expect([ada?.words.toSorted(), ben?.words.toSorted(), decoded(cloud.file.bytes).toSorted()]).toEqual([all, all, all])
})
