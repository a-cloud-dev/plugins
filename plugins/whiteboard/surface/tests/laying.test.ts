import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { Stage } from '../draw/stage.ts'
import { adding } from '../model/board.ts'
import type { Thing } from '../model/thing.ts'
import { Clip } from '../tools/clip.ts'
import { Editor } from '../tools/editor.ts'
import { built, TEMPLATES, type Template } from '../tools/templates.ts'
import { box, Drive, Hall, isEven, sit, until, type Desk } from './stand.ts'

type Person = Desk & { clip: Clip; editor: Editor }

let there: Desk[] = []
beforeAll(() => {
  vi.stubGlobal('document', { createElement: () => ({ style: {}, setAttribute: () => undefined, getContext: () => ({}) }) })
  vi.stubGlobal('requestAnimationFrame', () => 0)
})
afterEach(() => {
  there.forEach(({ room }) => room.stop())
  there = []
})

const measure = (text: string, size: number): number => (text.length * size) / 2
const things = (name: Template): Thing[] => built(name, ([en]) => en)
const words = (held: readonly Thing[]): string[] => held.map(({ kind, text }) => `${kind} ${text}`).sort()

async function person(hall: Hall, drive: Drive, name: string): Promise<Person> {
  const desk = await sit(hall, drive, name)
  there.push(desk)
  const { board, room } = desk
  const stage: Stage = Reflect.construct(Stage, [{ host: { append: () => undefined }, board, measure, picture: () => null, label: () => '' }])
  stage.size(1200, 800, 1)
  const editor = new Editor({ board, stage, measure, me: name, onChange: () => room.soon() })
  const clip: Clip = Reflect.construct(Clip, [editor, { urls: new Map() }, measure, { refused: () => undefined }])
  return { ...desk, editor, clip }
}

async function two(): Promise<readonly [Person, Person]> {
  const [hall, drive] = [new Hall(), new Drive()]
  const both = [await person(hall, drive, '1'), await person(hall, drive, '2')] as const
  await until(() => isEven(both))
  return both
}

function hangsTogether(all: readonly Thing[]): void {
  const known = new Set(all.map(({ id }) => id))
  for (const { frame, start, end } of all) for (const id of [frame, start?.id, end?.id]) expect(id == null || known.has(id)).toBe(true)
}

function copied(clip: Clip): ClipboardEvent {
  const data = new Map<string, string>()
  const clipboardData = { files: [], setData: (kind: string, text: string) => data.set(kind, text), getData: (kind: string) => (kind === 'text/plain' ? data.get(kind) : '') }
  const maker: Function = Event
  const event: ClipboardEvent = Reflect.construct(maker, ['copy'])
  Object.assign(event, { clipboardData })
  clip.copy(event, false)
  return event
}

describe('templates from the menu', () => {
  it.each(TEMPLATES)('%s twice leaves both whole, and what was written in the first', async (name) => {
    const [mine] = await two()
    mine.clip.lay(things(name))
    const first = mine.board.all()
    const note = first.find(({ kind }) => kind !== 'line')
    mine.editor.patch([[note?.id ?? '', { text: 'Written by hand' }]])
    mine.clip.lay(things(name))

    expect(mine.board.size).toBe(2 * first.length)
    expect(mine.board.get(note?.id ?? '')?.text).toBe('Written by hand')
    hangsTogether(mine.board.all())
    mine.editor.undo()
    expect(mine.board.all().map(({ id }) => id).sort()).toEqual(first.map(({ id }) => id).sort())
  })

  it('of two people at once are both whole', async () => {
    const both = await two()
    const [mine, theirs] = both
    mine.clip.lay(things('retro'))
    theirs.clip.lay(things('kanban'))
    await until(() => isEven(both))

    expect(words(mine.board.all())).toEqual(words([...things('retro'), ...things('kanban')]))
    hangsTogether(mine.board.all())
  })

  it('is laid once where two windows open a new board with it', async () => {
    const both = await two()
    for (const { clip } of both) clip.lay(things('flow'), true)
    await until(() => isEven(both))
    expect(both[0].board.size).toBe(things('flow').length)
  })
})

describe('copied things', () => {
  const held = [box('f', { kind: 'frame', w: 400, h: 400 }), box('a', { frame: 'f' }), box('b', { x: 200, frame: 'f' })]

  it('pasted twice, also by two people at once, are all there', async () => {
    const both = await two()
    const [mine, theirs] = both
    mine.change(adding(held))
    await until(() => isEven(both) && theirs.board.size === 3)
    for (const { editor } of both) editor.choose(['f'])
    const events = both.map(({ clip }) => copied(clip))
    for (let round = 0; round < 2; round += 1) both.forEach(({ clip }, at) => events[at] && clip.paste(events[at]))
    await until(() => isEven(both) && mine.board.size >= 15)

    expect(mine.board.size).toBe(15)
    expect(held.map(({ id }) => mine.board.get(id)?.x)).toEqual([0, 0, 200])
    hangsTogether(mine.board.all())
  })
})
