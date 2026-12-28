import type { SurfaceFact, SurfaceField, SurfaceSection } from '@a-cloud/ui/surface'
import { expect, test } from 'vitest'
import { speakerOf } from '../core/words.ts'
import { askForm, isAskable, type AskAny } from './asking.ts'
import { amount, check, choice, text } from './fields.ts'
import type { FormSpec, Values } from './FormDialog.tsx'

type Asked = Parameters<AskAny>[0]
type Part = SurfaceField<unknown> | SurfaceFact | SurfaceSection

const say = speakerOf('de')

const answering = (...answers: (Record<string, unknown> | null)[]) => {
  const asked: Asked[] = []
  const dialog: AskAny = async (one) => {
    asked.push(one)
    const values = answers.shift()
    return values ? { values, changed: Object.keys(values) } : null
  }
  return { asked, dialog }
}

const heard = (spec: Omit<FormSpec, 'done'>, ...reasons: (string | null)[]) => {
  const calls: { values: Values; changed: string[] }[] = []
  const done: FormSpec['done'] = async (values, changed) => {
    calls.push({ values, changed: [...changed] })
    return reasons.shift() ?? null
  }
  return { calls, spec: { ...spec, done } }
}

const partsOf = (asked: Asked | undefined): Part[] => Object.values(asked?.fields ?? {})

test('a length is asked in centimetres and handed on in points, an untouched one exactly as it was', async () => {
  const { calls, spec } = heard({ words: ['Size', 'Größe'], start: { w: 72, h: 100.123 }, fields: [amount('w', ['Width', 'Breite'], { unit: 'length', least: 0, most: 720 }), amount('h', ['Height', 'Höhe'], { unit: 'length' })] })
  const { asked, dialog } = answering({ f0: 5.08 })

  await askForm(dialog, say, spec)

  expect(partsOf(asked[0])[0]).toMatchObject({ kind: 'number', label: 'Breite', unit: 'cm', value: 2.54, least: 0, most: 25.4, required: true })
  expect(calls).toEqual([{ values: { w: 144, h: 100.123 }, changed: ['w'] }])
})

test('fields stand under the heading they were given, choices keep their order', async () => {
  const { spec } = heard({ words: ['Page', 'Seite'], start: { on: null, way: 'x', name: '' }, fields: [text('name', ['Name', 'Name']), choice('way', ['Way', 'Art'], [['2', ['Two', 'Zwei']], ['1', ['One', 'Eins']]], { section: ['Look', 'Aussehen'] }), check('on', ['On', 'An'])] })
  const { asked, dialog } = answering(null)

  await askForm(dialog, say, spec)

  expect(asked[0]?.fields).toEqual({
    f0: { kind: 'text', label: 'Name', value: '', maxLength: 10_000 },
    s1: { kind: 'section', title: 'Aussehen', fields: { f1: { kind: 'select', label: 'Art', value: null, options: [{ value: '2', label: 'Zwei' }, { value: '1', label: 'Eins' }] }, f2: { kind: 'checkbox', label: 'An', value: null } } },
  })
})

test('what cannot be done is asked again with the reason and everything already written', async () => {
  const { calls, spec } = heard({ words: ['Name', 'Name'], start: { a: 'x', b: '' }, fields: [text('a', ['A', 'A']), text('b', ['B', 'B'])] }, '', 'Zu lang', null)
  const { asked, dialog } = answering({ f0: 'y' }, { f1: 'long' }, { f1: 'ok' })

  await askForm(dialog, say, spec)

  expect(asked.map(({ errors }) => errors)).toEqual([undefined, { f1: 'Hier fehlt noch eine Angabe.' }, undefined])
  expect(asked.map(({ error }) => error)).toEqual([undefined, undefined, 'Zu lang'])
  expect(partsOf(asked[2])).toMatchObject([{ value: 'y' }, { value: 'long' }])
  expect(calls.at(-1)).toEqual({ values: { a: 'y', b: 'ok' }, changed: ['a', 'b'] })
})

test('an empty number that may stay empty is not called mixed, words that are too long are cut', async () => {
  const { spec } = heard({ words: ['x'.repeat(300), 'x'.repeat(300)], start: { stop: null, size: null }, fields: [amount('stop', ['Stop', 'Ende'], { empty: true }), amount('size', ['Size', 'Größe'], { unit: 'pt' })] })
  const { asked, dialog } = answering(null)

  await askForm(dialog, say, spec)

  expect(asked[0]?.title).toHaveLength(200)
  expect(asked[0]?.fields).toEqual({ f0: { kind: 'number', label: 'Ende' }, f1: { kind: 'number', label: 'Größe', value: null, unit: 'pt', required: true } })
})

test('a question without fields says itself why it could not be done', async () => {
  const { spec } = heard({ words: ['Leave?', 'Verlassen?'], note: ['Gone', 'Weg'], danger: true, start: {}, fields: [] }, 'Gesperrt')
  const { asked, dialog } = answering({}, null)

  await askForm(dialog, say, spec)

  expect(asked).toMatchObject([{ description: 'Weg', danger: true }, { description: 'Weg', danger: true, error: 'Gesperrt' }])
})

test('where the cloud may not ask again, our own window goes on with what was written', async () => {
  const { calls, spec } = heard({ words: ['Name', 'Name'], start: { a: 'x' }, fields: [text('a', ['A', 'A'])] }, 'Zu lang')
  const answers = [Promise.resolve({ values: { f0: 'y' }, changed: ['f0'] }), Promise.reject(new Error('only right after a click'))]

  const instead = await askForm(() => answers.shift() ?? Promise.resolve(null), say, spec)
  await instead?.done?.(instead.start, new Set())

  expect(instead).toMatchObject({ start: { a: 'y' }, note: ['Zu lang', 'Zu lang'] })
  expect(calls.at(-1)).toEqual({ values: { a: 'y' }, changed: ['a'] })
})

test('two to four numbers stand beside each other, other short windows stay in one column', async () => {
  const columnsOf = async (...fields: FormSpec['fields']) => {
    const { asked, dialog } = answering(null)
    await askForm(dialog, say, { words: ['A', 'A'], start: {}, fields, done: () => undefined })
    return asked[0]?.columns
  }
  const number = (key: string) => amount(key, ['A', 'A'])

  expect(await columnsOf(number('a'), number('b'))).toBe(2)
  expect(await columnsOf(number('a'), number('b'), number('c'), number('d'))).toBe(2)
  expect(await columnsOf(number('a'))).toBeUndefined()
  expect(await columnsOf(number('a'), text('b', ['B', 'B']))).toBeUndefined()
})

test('a cancelled dialog does nothing', async () => {
  const { calls, spec } = heard({ words: ['Name', 'Name'], start: {}, fields: [text('a', ['A', 'A'])] })

  await askForm(answering(null).dialog, say, spec)

  expect(calls).toEqual([])
})

test('a dialog the cloud cannot draw stays our own', () => {
  const of = (...fields: FormSpec['fields']) => isAskable({ words: ['A', 'A'], start: { long: 'x'.repeat(2001) }, fields, done: () => undefined })
  expect(of(text('a', ['A', 'A']))).toBe(true)
  expect(of({ key: 'a', words: ['A', 'A'], type: 'own', draw: () => null })).toBe(false)
  expect(of(text('long', ['A', 'A']))).toBe(false)
  expect(of(text('a', ['A', 'A'], { long: true }))).toBe(true)
  expect(of(text('a', ['A', 'A'], { long: true, endless: true }))).toBe(false)
  expect(of(amount('a', ['A', 'A'], { unit: 'pt', step: 6 }), amount('b', ['B', 'B'], { least: 1 }))).toBe(true)
  expect(of(...Array.from({ length: 25 }, (_, at) => text(String(at), ['A', 'A'])))).toBe(false)
})

test('a password is asked as one, has no start, and counts only as it was written last', async () => {
  const { calls, spec } = heard({ words: ['Protect', 'Schützen'], start: { password: '', again: '' }, fields: [text('password', ['Password', 'Kennwort'], { secret: true }), text('again', ['Again', 'Noch einmal'], { secret: true })] }, 'Verschieden', null)
  const asked: Asked[] = []
  const answers = [{ f0: 'eins', f1: 'zwei' }, { f0: '', f1: '' }]
  const dialog: AskAny = async (one) => {
    asked.push(one)
    return { values: answers.shift() ?? {}, changed: [] }
  }

  await askForm(dialog, say, spec)

  expect(partsOf(asked[0])).toEqual([{ kind: 'password', label: 'Kennwort', maxLength: 10_000 }, { kind: 'password', label: 'Noch einmal', maxLength: 10_000 }])
  expect(partsOf(asked[1])).toEqual(partsOf(asked[0]))
  expect(calls.map(({ values }) => values)).toEqual([{ password: 'eins', again: 'zwei' }, { password: '', again: '' }])
})

test('what is only read stands as a line, numbers as people write them and words as they are', async () => {
  const fact = (key: string) => ({ key, words: ['Name', 'Name'], type: 'fact' }) as const
  const { calls, spec } = heard({ words: ['Count', 'Zählen'], start: { count: 12, name: 'Blatt 1' }, fields: [fact('count'), fact('name'), fact('none')] }, null)
  const { asked, dialog } = answering({})

  await askForm(dialog, say, spec)

  expect(partsOf(asked[0])).toEqual([{ kind: 'fact', label: 'Name', value: '12' }, { kind: 'fact', label: 'Name', value: 'Blatt 1' }, { kind: 'fact', label: 'Name', value: '' }])
  expect(calls).toEqual([{ values: { count: 12, name: 'Blatt 1' }, changed: [] }])
})

test('an example is shown, and a number may lie between two steps of the arrows', async () => {
  const { spec } = heard({ words: ['A', 'A'], start: { range: '', turn: 0, to: 1.149999976158142, lines: 3 }, fields: [text('range', ['Range', 'Bereich'], { hint: ['A1:B2', 'A1:C3'] }), amount('turn', ['Turn', 'Drehung'], { step: 15 }), amount('to', ['To', 'Bis'], { fraction: true }), amount('lines', ['Lines', 'Zeilen'])] })
  const { asked, dialog } = answering(null)

  await askForm(dialog, say, spec)

  expect(partsOf(asked[0])).toEqual([
    { kind: 'text', label: 'Bereich', value: '', maxLength: 10_000, example: 'A1:C3' },
    { kind: 'number', label: 'Drehung', value: 0, step: 15, between: true, required: true },
    { kind: 'number', label: 'Bis', value: 1.15, between: true, required: true },
    { kind: 'number', label: 'Zeilen', value: 3, required: true },
  ])
})

test('a window that only says something asks for no answer', async () => {
  const { asked, dialog } = answering(null)

  await askForm(dialog, say, { words: ['Word count', 'Wörter zählen'], start: { a: 3 }, fields: [{ key: 'a', words: ['Words', 'Wörter'], type: 'fact' }] })

  expect(asked).toHaveLength(1)
  expect(asked[0]).not.toHaveProperty('confirm')
})
