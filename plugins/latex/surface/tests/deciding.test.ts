import { ChangeSet } from '@codemirror/state'
import { expect, test } from 'vitest'
import { Deciding } from '../core/deciding.ts'
import { Shared } from '../core/shared.ts'

type Stored = { batch: string; data: string }

class Room {
  readonly log: Stored[] = []

  take(operations: string[], { after, batch }: { after: number; batch: string }): 'stored' | 'behind' {
    if (after !== this.log.length) return 'behind'
    this.log.push(...operations.map((data) => ({ batch, data })))
    return 'stored'
  }
}

let count = 0
const named = () => `b${(count += 1)}`

function person(room: Room) {
  const shared = new Shared()
  shared.start(0, JSON.stringify({ files: { a: 'the old quay' } }))
  const deciding = new Deciding(shared)
  const hear = () => {
    const batches = new Set<string>()
    for (const operation of room.log.slice(shared.version)) {
      shared.receive(operation)
      shared.version += 1
      batches.add(operation.batch)
    }
    deciding.heard(batches)
  }
  const swap = (from: string, to: string) => () => {
    const doc = shared.text('a')!
    const at = doc.toString().indexOf(from)
    return at < 0 ? null : ChangeSet.of({ from: at, to: at + from.length, insert: to }, doc.length)
  }
  const take = async (operations: string[], options: { after: number; batch: string }) => ({ outcome: room.take(operations, options) })
  return { shared, deciding, hear, swap, take }
}

const accept = (find: () => ChangeSet | null) => ({ id: '7', isIn: true, file: 'a', find })

test('two people who accept at once put it in once', async () => {
  const room = new Room()
  const [ada, ben] = [person(room), person(room)]
  const [one, other] = [ada.deciding.add(accept(ada.swap('old', 'old old'))), ben.deciding.add(accept(ben.swap('old', 'old old')))]
  await ada.deciding.next(ada.take, named)
  await ben.deciding.next(ben.take, named)
  ada.hear()
  ben.hear()
  await ben.deciding.next(ben.take, named)
  expect([await one, await other]).toEqual(['done', 'done'])
  expect(room.log).toHaveLength(1)
  expect([String(ada.shared.text('a')), String(ben.shared.text('a'))]).toEqual(['the old old quay', 'the old old quay'])
})

test('a break before the answer neither loses nor doubles it', async () => {
  const room = new Room()
  const ada = person(room)
  const done = ada.deciding.add(accept(ada.swap('old', 'old old')))
  const breaks = async (operations: string[], options: { after: number; batch: string }) => {
    room.take(operations, options)
    throw new Error('gone')
  }
  await expect(ada.deciding.next(breaks, named)).rejects.toThrow()
  await ada.deciding.next(ada.take, named)
  expect(room.log).toHaveLength(1)
  ada.hear()
  await ada.deciding.next(ada.take, named)
  expect(await done).toBe('done')
  expect(String(ada.shared.text('a'))).toBe('the old old quay')
})

test('who comes later finds text and decision together', async () => {
  const room = new Room()
  const [ada, late] = [person(room), new Shared()]
  void ada.deciding.add(accept(ada.swap('old', 'new')))
  await ada.deciding.next(ada.take, named)
  ada.hear()
  late.start(1, ada.shared.snapshot())
  expect([String(late.text('a')), late.decided('7')]).toEqual(['the new quay', true])
})

test('a decision is taken back together with its text', async () => {
  const room = new Room()
  const ada = person(room)
  void ada.deciding.add(accept(ada.swap('old', 'new')))
  await ada.deciding.next(ada.take, named)
  ada.hear()
  const back = ada.deciding.add({ id: '7', isIn: false, file: 'a', find: ada.swap('new', 'old') })
  await ada.deciding.next(ada.take, named)
  ada.hear()
  expect([await back, String(ada.shared.text('a')), ada.shared.decided('7')]).toEqual(['done', 'the old quay', false])
})

test('what has gone from the text is not accepted', async () => {
  const ada = person(new Room())
  const done = ada.deciding.add(accept(ada.swap('missing', 'x')))
  await ada.deciding.next(ada.take, named)
  expect(await done).toBe('gone')
})
