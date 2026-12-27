import { expect, test } from 'vitest'
import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import { WordSession } from './session.ts'

const slowEngine = () => {
  const calls: string[] = []
  const engine = {
    call: async (method: string, id: string, params: string) => {
      if (method === 'act') calls.push(id === 'text.insert' ? JSON.parse(params).text : id)
      await new Promise((resolve) => setTimeout(resolve, 5))
      return method === 'disabled' ? [] : { value: null, requests: [], view: { revision: 1, changed: [], pages: [] } }
    },
  }
  return { calls, engine: engine as unknown as Engine }
}

test('letters typed while the engine works stay before the next command', async () => {
  const { calls, engine } = slowEngine()
  const session = new WordSession(engine, () => undefined)

  for (const letter of 'Hello') session.type(letter)
  await session.run('text.newParagraph')

  expect(calls).toEqual(['H', 'ello', 'text.newParagraph'])
})
