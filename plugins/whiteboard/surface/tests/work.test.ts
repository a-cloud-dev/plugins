import { describe, expect, it } from 'vitest'
import type { Words } from '../core/words.ts'
import { bounds, contains } from '../model/geometry.ts'
import { asNotes, linesOf } from '../tools/lines.ts'
import { Clip } from '../tools/clip.ts'
import { clockOf, leftOf, Meeting, spent, votable, votingOf } from '../tools/meeting.ts'
import { found } from '../tools/search.ts'
import { TEMPLATES, built } from '../tools/templates.ts'
import { box } from './stand.ts'

const say = ([en]: Words): string => en

describe('a template', () => {
  it.each(TEMPLATES)('%s hangs together', (name) => {
    const things = built(name, say)
    const known = new Map(things.map((thing) => [thing.id, thing]))

    expect(known.size).toBe(things.length)
    expect(things.length).toBeGreaterThan(6)
    for (const { frame, start, end } of things) for (const id of [frame, start?.id, end?.id]) expect(id == null || known.has(id)).toBe(true)
    for (const thing of things) {
      const frame = thing.frame === null ? undefined : known.get(thing.frame)
      if (frame) expect(contains(frame, bounds(thing, (id) => known.get(id)))).toBe(true)
    }
  })

  it('has words in both languages', () => {
    const texts = (at: 0 | 1) => TEMPLATES.map((name) => built(name, (words) => words[at]).map(({ text }) => text).join(' '))
    texts(0).forEach((text, at) => expect(text).not.toBe(texts(1)[at]))
  })
})

describe('lines', () => {
  it('become notes without their marks', () => expect(linesOf('- one\n\n 2. two \n• three\n1984 was good')).toEqual(['one', 'two', 'three', '1984 was good']))

  it('lie beside each other', () => {
    const notes = asNotes(Array.from({ length: 30 }, (_, at) => `line ${at}`), { x: 0, y: 0 }, 'Mara')
    expect(new Set(notes.map(({ x, y }) => `${x}/${y}`)).size).toBe(30)
    expect(notes[7]).toMatchObject({ kind: 'note', text: 'line 7', by: 'Mara' })
  })
})

describe('a voting', () => {
  const [note, title] = [box('n', { kind: 'note' }), box('t', { kind: 'text', text: 'Ideas' })]

  it('is about notes, about words only where there are none', () => {
    expect(votable([title, note], [])).toEqual(['n'])
    expect(votable([title], [])).toEqual(['t'])
    expect(votable([title, note], [title])).toEqual(['t'])
  })

  it('counts what I gave', () => {
    const voting = votingOf({ id: 1, question: 'x', each: 3, things: ['a', 4], mine: [{ thing: 'a', count: 2 }], ended: null, results: [], people: 0 })
    expect(voting && [voting.isOpen, voting.things, spent(voting)]).toEqual([true, ['a'], 2])
  })
})

describe('copying pictures', () => {
  it.each([
    [1000, [], true],
    [8_000_001, ['heavy'], false],
  ])('of %i letters says when they are too large for another board', (length, said, isIn) => {
    const told: string[] = []
    const data = new Map<string, string>()
    const chosen = [box('a', { kind: 'picture', picture: 'p1' })]
    const pictures = { urls: new Map([['p1', `data:image/png;base64,${'A'.repeat(length)}`]]) }
    const clip = Reflect.construct(Clip, [{ chosen, withContents: () => chosen }, pictures, () => 10, { refused: (why: string) => told.push(why) }])
    clip.copy({ clipboardData: { setData: (kind: string, text: string) => data.set(kind, text) }, preventDefault: () => undefined }, false)
    expect(told).toEqual(said)
    expect(data.get('text/html')?.includes('image/png')).toBe(isIn)
    expect(data.get('text/html')?.includes('p1')).toBe(true)
  })
})

describe('a voting about very many things', () => {
  it('takes the first 400 and says so', () => {
    const sent: { things?: unknown[] }[] = []
    let hear: (message: { type: string; data: unknown }) => void = () => undefined
    const area = { onMessage: (heard: typeof hear) => (hear = heard), send: (_type: string, data: { things?: unknown[] }) => sent.push(data) }
    const all = Array.from({ length: 401 }, (_, at) => box(`n${at}`, { kind: 'note' }))
    const meeting = Reflect.construct(Meeting, [area, { board: { all: () => all }, chosen: [] }])
    let told = 0
    meeting.onMany = () => (told += 1)
    hear({ type: 'ask', data: { question: '', each: 1, chosen: false } })
    expect([sent[0]?.things?.length, told]).toEqual([400, 1])
  })
})

describe('a small note while a voting runs', () => {
  it('takes one vote with a press and gives it back with the next', () => {
    const sent: unknown[] = []
    let hear: (message: { type: string; data: unknown }) => void = () => undefined
    const area = { onMessage: (heard: typeof hear) => (hear = heard), send: (_type: string, data: unknown) => sent.push(data) }
    const meeting = Reflect.construct(Meeting, [area, null])
    hear({ type: 'voting', data: { id: 1, question: 'x', each: 1, things: ['a', 'b'], mine: [], ended: null, results: [], people: 0 } })
    expect(meeting.tapped('a')).toBe(false)
    meeting.isSmall = true
    expect([meeting.tapped('a'), meeting.tapped('b'), meeting.tapped('a'), meeting.tapped('c')]).toEqual([true, true, true, false])
    expect(sent).toMatchObject([{ thing: 'a', count: 1 }, { thing: 'a', count: 0 }])
  })
})

describe('the clock', () => {
  it('runs from what the server says and never below nothing', () => {
    const clock = clockOf({ left: 60, runs: true }, 5000)
    expect(clock && [leftOf(clock, 5000), leftOf(clock, 35_000), leftOf(clock, 99_000)]).toEqual([60, 30, 0])
    const still = clockOf({ left: 60, runs: false }, 5000)
    expect(still && leftOf(still, 99_000)).toBe(60)
  })
})

describe('searching', () => {
  const things = [box('b', { y: 500, text: 'Größe der Bühne' }), box('a', { text: 'Bühne und Licht' }), box('c', { text: '' })]

  it('finds every word in any order, from the top', () => {
    expect(found(things, 'BUHNE').map(({ id }) => id)).toEqual(['a', 'b'])
    expect(found(things, 'bühne grö').map(({ id }) => id)).toEqual(['b'])
  })

  it('finds nothing for nothing', () => expect([...found(things, ' '), ...found(things, 'ton')]).toEqual([]))
})

