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

test('when the window that saves was closed and the cloud has not noticed, another one saves', async () => {
  const { cloud, people } = await together('Ada', 'Ben')
  cloud.offline.add('Ada')
  people[1]?.write('boat')
  await later(3000)
  await Promise.all([people[1]?.live.save(), later(1000)])
  expect(inFile(cloud)).toEqual(['start'])
  await later(15_000)
  await Promise.all([people[1]?.live.save(), later(1000)])
  expect(inFile(cloud)).toEqual(['boat', 'start'])
  expect(cloud.saves).toBe(1)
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

test('words waiting in the room ask to be saved as soon as the file is opened, without a key', async () => {
  const { cloud, people } = await together('ada')
  people[0]?.write('waiting')
  await later(200)
  people[0]?.live.stop()
  expect(inFile(cloud)).toEqual(['start'])
  await later(1000)

  const back = new Person(cloud, 'ada').come()
  await later(500)
  expect(back.works).toBeGreaterThan(0)
  void back.live.save()
  await later(200)

  expect(inFile(cloud)).toEqual(['start', 'waiting'])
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
  expect(people.map(({ isCut }) => isCut)).toEqual([false, true])
  cloud.back('ben')
  expect(await agree(cloud, people)).toEqual(['from the train', 'meanwhile', 'start'])
  expect(people[1]?.isCut).toBe(false)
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

test('a slow line is let in while another writes without a pause', async () => {
  const { cloud, people } = await together('ada', 'ben')
  cloud.slow.add('ada')
  people[0]?.write('slow')
  for (let count = 0; count < 25; count += 1) {
    people[1]?.write(`ben ${count}`)
    await later(100)
  }
  expect(people[1]?.words).toContain('slow')
  expect(await agree(cloud, people)).toHaveLength(27)
})

test('a step that comes while another is taken in is not passed over', async () => {
  const { cloud, people } = await together('ada', 'ben', 'cem')
  cloud.takes = 150
  const before = people.map(({ renewed }) => renewed)
  for (let count = 0; count < 120; count += 1) {
    people[count % 3]?.write(`word ${count}`)
    await later(7 + ((count * 31) % 29))
  }
  expect(await agree(cloud, people)).toHaveLength(121)
  expect(people.map(({ renewed }) => renewed)).toEqual(before)
})

test('an update of the app ends the room and says so once, what is written afterwards stays', async () => {
  const { cloud, people } = await together('ada', 'ben')
  const [ada, ben] = people
  ada?.write('before')
  await later(600)
  cloud.update()
  await later(100)
  expect(people.map(({ shut, live }) => [shut, live.on])).toEqual([[1, false], [1, false]])
  ada?.write('later')
  ben?.write('too')
  await later(3000)
  const saving = Promise.all(people.map(({ live }) => live.save()))
  await later(8000)
  expect(await saving).toEqual(['saved', 'saved'])
  expect(inFile(cloud)).toEqual(['before', 'later', 'start', 'too'])
  const again = new Person(cloud, 'cem').come()
  await later(4000)
  expect(again.live.on).toBe(true)
  expect(again.words.toSorted()).toEqual(['before', 'later', 'start', 'too'])
})

test('an update of the app while a word is on its way holds nothing up and loses nothing', async () => {
  const { cloud, people } = await together('ada', 'ben')
  const [ada] = people
  cloud.slow.add('ada')
  ada?.write('halfway')
  await later(500)
  cloud.update()
  ada?.write('after')
  const saving = ada?.live.save()
  await later(8000)
  expect(await Promise.race([saving, Promise.resolve('stuck')])).toBe('saved')
  expect(inFile(cloud)).toEqual(['after', 'halfway', 'start'])
})

test('who comes with a file saved outside the room and who sits in it end with the same text', async () => {
  const { cloud, people } = await together('ada')
  people[0]?.write('mine')
  await later(4000)
  await agree(cloud, people)
  cloud.put([...inFile(cloud), 'outside'])
  const ben = new Person(cloud, 'ben').come()
  await later(9000)
  expect([...people, ben].map(({ live, words }) => [live.on, words.toSorted()])).toEqual([
    [true, ['mine', 'outside', 'start']],
    [true, ['mine', 'outside', 'start']],
  ])
})

test('a key after a rest goes to the room at once, keys in a row at most a tenth of a second later', async () => {
  const { cloud, people } = await together('ada')
  const told = () => cloud.ops.filter(({ data }) => data.includes('"step"')).map(({ data }) => data).join()
  people[0]?.write('first')
  await later(20)
  expect(told()).toContain('first')
  people[0]?.write('second')
  await later(10)
  people[0]?.write('third')
  await later(110)
  expect(told()).toContain('second')
  expect(told()).toContain('third')
  expect(cloud.ops.filter(({ data }) => data.includes('"step"')).length).toBe(2)
})

test('what is written while a bundle is under way is held for a closing tab, and given back once it is sent', async () => {
  const { cloud, people } = await together('ada')
  cloud.slow.add('ada')
  people[0]?.write('under way')
  await later(20)
  people[0]?.write('behind it')
  await later(20)

  const held = cloud.held.get('ada')?.join() ?? ''
  expect(JSON.parse(held)).toMatchObject({ t: 'step', text: expect.stringContaining('"more":["behind it"],"less":[]') })

  await later(2000)
  expect(cloud.held.get('ada') ?? []).toEqual([])
  cloud.slow.clear()
  expect(await agree(cloud, people)).toEqual(['behind it', 'start', 'under way'])
})

test('what was taken back before it was sent is not held any more', async () => {
  const { cloud, people } = await together('ada')
  cloud.slow.add('ada')
  people[0]?.write('under way')
  await later(20)
  people[0]?.write('behind it')
  await later(20)
  people[0]?.unwrite('behind it')
  await later(20)
  expect(cloud.held.get('ada')).toEqual([])
})

test('the first letter after a bundle is held at once, it does not wait for the next one', async () => {
  const { cloud, people } = await together('ada')
  people[0]?.write('sent')
  await later(20)
  people[0]?.write('letter')
  await later(5)
  expect(cloud.held.get('ada')?.join()).toContain('letter')
  await later(200)
  expect(cloud.held.get('ada') ?? []).toEqual([])
})

test('a letter typed while its bundle is being packed is held again once the bundle is on its way', async () => {
  const { cloud, people } = await together('ada')
  cloud.slow.add('ada')
  cloud.onSend = () => people[0]?.quietly('between')
  people[0]?.write('packed')
  await later(30)
  expect(cloud.held.get('ada')?.join()).toContain('between')
})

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
