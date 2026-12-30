import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { de } from './texts/de/index.ts'
import { en } from './texts/en/index.ts'

const frame = { id: 1, title: 'Survey', state: 'closed', edit: true, share: true, answers: true, owner: true }
const answers = { frame, part: '', names: false, total: 0, hidden: 3, from: 0, item: '', is: '', items: [], linked: null, tell: '', summary: [], rows: [] }

const shown = async (part: Partial<typeof answers>, locale = 'en') => {
  const page = await openPage({ view: 'Answers', locale, data: { ...answers, ...part } })
  const said = JSON.stringify([...page.all('Empty'), ...page.all('Text')].map(({ props, children }) => [props, children]))
  page.close()
  return said
}

test('a closed form without names says that the rest stays unseen', async () => {
  expect(await shown({})).toContain('3 answers are not shown, so that nobody can be recognised.')
  expect(await shown({ total: 5 })).toContain('3 answers are not shown, so that nobody can be recognised.')
  expect(await shown({ total: 5, hidden: 1 }, 'de')).toContain('Eine Antwort wird nicht gezeigt, damit niemand zu erkennen ist.')
})

test('an open form says that the rest follows', async () => {
  expect(await shown({ frame: { ...frame, state: 'open' }, total: 5 })).toContain('3 more follow as soon as five are together.')
})

test('whoever switches names off reads before what it costs', () => {
  expect(en['rules.names.off']).toContain('Answers are shown in groups of five, also after closing. With fewer than five answers you see none.')
  expect(de['rules.names.off']).toContain('Antworten werden in Fünfergruppen gezeigt, auch nach dem Schließen. Bei weniger als fünf Antworten siehst du keine.')
})
