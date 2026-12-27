import { expect, test } from 'vitest'
import type { LettersData, ListData } from '../surface/list/types.ts'
import { list, mail, message, open, row } from './testkit.ts'

test('a conversation of 200 messages opens folded and shows more when asked', async () => {
  const messages = Array.from({ length: 200 }, (_, at) => ({ ...message, id: `n${at}`, body: at === 199 ? message.body : null }))
  const page = await mail({ open: { ...open, messages } })
  const drawn = () => page.all('Surface').flatMap((one) => (one.props.name === 'letters' ? [one.props] : []))
  const closed = () => drawn().flatMap((one) => (one.data as LettersData).closed.map(({ id }) => id))
  expect(closed().sort()).toEqual(['n0', 'n1', 'n196', 'n197', 'n198', 'n2'])
  await page.press(page.find('Button', 'Show 193 more messages'))
  expect(closed()).toHaveLength(56)
  await page.press(page.find('Button', 'Show 143 more messages'))
  await page.press(page.find('Button', 'Show 93 more messages'))
  await page.press(page.find('Button', 'Show 43 more messages'))
  expect(closed()).toHaveLength(199)
  expect(drawn().every((one) => Number(one.height) <= 4000)).toBe(true)
})

test('a long list sends only the rows near the view', async () => {
  const rows = Array.from({ length: 400 }, (_, at) => row(`r${at}`, 'x'.repeat(2000)))
  const page = await mail({ list: { rows, next: null } })
  const sent = () => page.find('Surface', 'Messages').props.data as unknown as ListData
  expect(sent().order).toHaveLength(400)
  expect([sent().rows[0]?.id, sent().rows.length]).toEqual(['r0', 120])
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'near', data: 'r200' })
  expect([sent().rows[0]?.id, sent().rows.at(-1)?.id]).toEqual(['r140', 'r259'])
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'near', data: 'r399' })
  expect(sent().rows.at(-1)?.id).toBe('r399')
  expect(JSON.stringify(sent()).length).toBeLessThan(200_000)
})
