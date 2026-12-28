import { expect, test } from 'vitest'
import type { LettersData, ListData } from '../surface/list/types.ts'
import { list, mail, message, open, row } from './testkit.ts'

test('a conversation of 200 messages opens folded and shows more when asked', async () => {
  const messages = Array.from({ length: 200 }, (_, at) => ({ ...message, id: `n${at}`, body: at === 199 ? message.body : null }))
  const page = await mail({ open: { ...open, messages } })
  const drawn = () => page.all('Surface').flatMap((one) => (one.props.name === 'letters' ? [one.props] : []))
  const closed = () => drawn().flatMap((one) => (one.data as LettersData).closed.map(({ id }) => id))
  expect(closed().sort()).toEqual(['n0', 'n198'])
  await page.press(page.find('Button', 'Show 197 more messages'))
  expect(closed()).toHaveLength(52)
  await page.press(page.find('Button', 'Show 147 more messages'))
  await page.press(page.find('Button', 'Show 97 more messages'))
  await page.press(page.find('Button', 'Show 47 more messages'))
  expect(closed()).toHaveLength(199)
  expect(drawn().every((one) => Number(one.height) <= 4000)).toBe(true)
})

test('four closed messages fold, three stand there', async () => {
  const closed = async (count: number) => {
    const messages = Array.from({ length: count }, (_, at) => ({ ...message, id: `n${at}`, body: at === count - 1 ? message.body : null }))
    const page = await mail({ open: { ...open, messages } })
    return page.all('Surface').flatMap((one) => (one.props.name === 'letters' ? (one.props.data as LettersData).closed : [])).length
  }
  expect(await closed(5)).toBe(2)
  expect(await closed(4)).toBe(3)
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
