import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { BLANK } from './shared/types.ts'

const boat = { ...BLANK, id: 'boat', kind: 'drop', title: 'Boat', options: [{ id: 'x', text: 'Nine', places: 1, goto: '' }, { id: 'y', text: 'Ten', places: null, goto: '' }] }
const items = [boat, { ...BLANK, id: 'part', kind: 'section', title: 'You' }, { ...BLANK, id: 'name', title: 'Name' }]
const head = { title: 'Harbour trip', intro: '', colour: '', picture: null, position: 50, logo: null }
const data = { id: 7, head, brand: null, items, full: [''], door: 'open', from: null, closed: '', names: true, once: false, progress: true, answered: false, own: null, start: {}, given: {}, code: null }

async function sent(answer: Reply, next: Partial<typeof data>) {
  const shown = await openPage({ view: 'Fill', data, visit: ({ method }) => (method === 'post' ? answer : { data: { ...data, ...next } }) })
  await shown.change(shown.find('Select', 'Boat'), 'x')
  await shown.press(shown.find('Button', 'Next'))
  await shown.press(shown.find('Button', 'Send'))
  const callouts = shown.all('Callout').map(({ props, children }) => `${props.title ?? ''} ${children.join('')}`)
  return { shown, callouts: callouts.join('\n') }
}

test('a choice that filled up meanwhile leads back to its page', async () => {
  const { shown, callouts } = await sent({ errors: { boat: 'Nine is full by now.' } }, { full: ['boat.x'] })
  expect(shown.all('Text').map(({ children }) => children.join(''))).toContain('Nine is full by now.')
  expect(callouts).toContain('Look at the red lines')
  expect(shown.find('Select', 'Boat').props.value).toBe('x')
  await shown.change(shown.find('Select', 'Boat'), 'y')
  expect(shown.all('Text').map(({ children }) => children.join(''))).not.toContain('Nine is full by now.')
  shown.close()
})

test('a question that was added meanwhile appears with its message', async () => {
  const added = { ...BLANK, id: 'new', title: 'Phone', needed: true }
  const { shown } = await sent({ errors: { new: 'Look at Phone again.' } }, { items: [boat, added, ...items.slice(1)] })
  expect(shown.find('TextField', 'Phone *').props.error).toBe('Look at Phone again.')
  shown.close()
})

test('whatever goes wrong is said', async () => {
  for (const [errors, words] of [[{ call: 'failed 0' }, 'No connection'], [{ '': 'This form takes no answers right now.' }, 'takes no answers'], [{ gone: 'A question is gone.' }, 'A question is gone.']] as const) {
    const { shown, callouts } = await sent({ errors }, {})
    expect(callouts).toContain('Not sent')
    expect(callouts).toContain(words)
    shown.close()
  }
})

test('two people change title and introduction without losing either', async () => {
  const { apply, diff } = await import('./shared/change.ts')
  const mine = diff({ head, items: [] }, { head: { ...head, title: 'Quay trip' }, items: [] })
  expect(mine.head).toEqual({ title: 'Quay trip' })
  expect(apply({ head: { ...head, intro: 'Bring a jacket' }, items: [] }, mine).head).toEqual({ ...head, title: 'Quay trip', intro: 'Bring a jacket' })
})
