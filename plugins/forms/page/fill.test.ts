import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { BLANK } from './shared/types.ts'

const items = [
  { ...BLANK, id: 'name', title: 'Your name', needed: true },
  { ...BLANK, id: 'part', kind: 'section', title: 'The day' },
  { ...BLANK, id: 'count', kind: 'number', title: 'How many?' },
]
const head = { title: 'Harbour festival', intro: '', colour: '', picture: null, position: 50, logo: null }
const data = { id: 7, head, brand: null, items, full: [], door: 'open', from: null, closed: '', names: true, once: false, progress: true, answered: false, own: null, start: {}, given: {}, code: null }
const open = (part: object = {}, visit = (_: Visit): Reply => ({ value: { thanks: '', code: null, marks: null } }), remembered = {}) => openPage({ view: 'Fill', data: { ...data, ...part }, visit, locale: 'de', remembered })
const wordsOf = (shown: Awaited<ReturnType<typeof open>>) => shown.all('Text').map(({ children }) => children.join(''))

test('nobody goes on past a missing answer, and the answer is sent in the way the server reads it', async () => {
  const shown = await open()
  await shown.press(shown.find('Button', 'Weiter'))
  expect(shown.find('TextField', 'Your name *').props.error).toBe('Bitte beantworte diese Frage.')
  await shown.change(shown.find('TextField', 'Your name *'), 'Ada')
  await shown.press(shown.find('Button', 'Weiter'))
  await shown.change(shown.find('TextField', 'How many?'), '1.200,5')
  await shown.press(shown.find('Button', 'Senden'))
  const sent = shown.visits.findLast(({ method }) => method === 'post')
  expect(sent).toMatchObject({ path: '/f/7', data: { names: true, values: { name: { text: 'Ada' }, count: { text: '1200.5' } } } })
  expect(wordsOf(shown)).toContain('Deine Antwort ist angekommen.')
  shown.close()
})

test('whether names are kept stands at the top', async () => {
  for (const [part, words] of [[{}, 'Dein Name wird'], [{ names: false }, 'Niemand kann sehen'], [{ names: false, once: true }, 'dass du teilgenommen hast']] as const) {
    const shown = await open(part)
    expect([...shown.all('Callout').map(({ props, children }) => `${props.title ?? ''} ${children.join('')}`), ...wordsOf(shown)].join(' ')).toContain(words)
    shown.close()
  }
})

test('what the server finds stands at its question', async () => {
  const shown = await open({ items: items.slice(0, 1) }, () => ({ errors: { name: 'Ausgebucht.' } }))
  await shown.change(shown.find('TextField', 'Your name *'), 'Ada')
  await shown.press(shown.find('Button', 'Senden'))
  expect(shown.find('TextField', 'Your name *').props.error).toBe('Ausgebucht.')
  shown.close()
})

test('a draft is there again after a reload', async () => {
  const shown = await open({}, undefined, { 'fill-7': { values: { name: { text: 'Ada' } }, at: 0 } })
  expect(shown.find('TextField', 'Your name *').props.value).toBe('Ada')
  shown.close()
})

test('a closed form says so in the words of its maker', async () => {
  const shown = await open({ door: 'closed', closed: 'Bis zum nächsten Jahr!', items: [] })
  expect(wordsOf(shown)).toEqual(['Bis zum nächsten Jahr!'])
  shown.close()
})
