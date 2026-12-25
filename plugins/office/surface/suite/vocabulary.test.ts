import { expect, test } from 'vitest'
import type { Session } from '../core/session.ts'
import { Vocabulary, wordsFrom, type Learned } from './vocabulary.ts'

function session() {
  const run: unknown[] = []
  return { run, session: { run: (id: string, params: unknown) => (run.push([id, params]), Promise.resolve()) } as unknown as Session }
}

test('own words are taught when a file opens, and nothing is asked without any', async () => {
  const one = session()
  await new Vocabulary('{"words":["Blorix"]}', () => undefined).apply(one.session)
  await new Vocabulary('', () => undefined).apply(one.session)
  expect(one.run).toEqual([['spell.learn', { words: ['Blorix'] }]])
})

test('a word added and one removed reach the engine whole and the server one by one', async () => {
  const sent: Learned[] = []
  const vocabulary = new Vocabulary('{"words":["Zimdal"]}', (learned) => sent.push(learned))
  const one = session()
  await vocabulary.add(one.session, 'Blorix')
  await vocabulary.add(one.session, 'Blorix')
  await vocabulary.remove(one.session, 'Zimdal')
  expect(one.run.at(-1)).toEqual(['spell.learn', { words: ['Blorix'] }])
  expect(sent).toEqual([{ word: 'Blorix', known: true }, { word: 'Blorix', known: true }, { word: 'Zimdal', known: false }])
})

test('broken content is the same as none', () => {
  expect(wordsFrom('{')).toEqual([])
})
