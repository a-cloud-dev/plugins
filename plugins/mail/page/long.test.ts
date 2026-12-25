import { expect, test } from 'vitest'
import type { LettersData } from '../surface/list/types.ts'
import { mail, message, open } from './testkit.ts'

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
