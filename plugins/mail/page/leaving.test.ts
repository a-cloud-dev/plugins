import { expect, test } from 'vitest'
import { body, mail, message, open, row } from './testkit.ts'

const leaving = (unsubscribe: object) => ({ open: { ...open, messages: [{ ...message, body: { ...body, unsubscribe } }] } })
const wayOf = (page: Awaited<ReturnType<typeof mail>>) => page.all('Surface').map((one) => (one.props.data as { head?: { leave: unknown } }).head?.leave).find(Boolean)

test('the way out of a newsletter is a button', async () => {
  const link = 'https://example.net/leave?id=7'
  const by = async (at_once: boolean, state: string) => wayOf(await mail(leaving({ link, at_once, state })))
  expect(await by(false, '')).toEqual({ word: 'Unsubscribe', link, how: 'page' })
  expect(await by(true, '')).toEqual({ word: 'Unsubscribe', link, how: 'ask' })
  expect(await by(true, 'done')).toEqual({ word: 'Unsubscribed', link: '', how: 'said' })
  expect(wayOf(await mail(leaving({ link: 'mailto:out@example.net', at_once: true, state: 'done' })))).toEqual({ word: 'Request sent', link: '', how: 'said' })
  expect(await by(true, 'failed')).toEqual({ word: 'Unsubscribe on their page', link, how: 'page' })
})

test('a newsletter is left with one click and one answer', async () => {
  const sent: unknown[] = []
  const page = await mail(leaving({ link: 'https://example.net/leave', at_once: true, state: '' }), (visit) => {
    if (visit.path === '/leave') sent.push(visit.data)
    return {}
  })
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'leave', data: '' })
  expect(page.find('Dialog').props.title).toBe('Unsubscribe from Lena Park?')
  await page.press(page.all('Button').find((one) => one.children.includes('Unsubscribe'))!)
  expect(sent).toEqual([{ message: message.id }])
})

test('a list that takes only a mail says whom it writes to', async () => {
  const page = await mail(leaving({ link: 'mailto:out%2B7@example.net?subject=leave', at_once: true, state: '' }))
  await page.fire(page.find('Surface', 'Lena Park'), 'message', { type: 'leave', data: '' })
  expect(JSON.stringify(page.find('Dialog'))).toContain('Mail writes to out+7@example.net that you want no more messages.')
})

test('a row of the list leaves a newsletter after a question', async () => {
  const sent: unknown[] = []
  const rows = [row('7', 'Tents', { face: 'Harbour News', leave: { message: 'm7', link: '' } }), row('8', 'Dinner')]
  const page = await mail({ list: { rows, next: null } }, (visit) => {
    if (visit.path === '/leave') sent.push(visit.data)
    return {}
  })
  const surface = page.find('Surface', 'Messages')
  expect((surface.props.data as { rows: { leave: boolean }[] }).rows.map((one) => one.leave)).toEqual([true, false])
  await page.fire(surface, 'message', { type: 'menu', data: { id: '7', act: 'leave' } })
  expect(page.find('Dialog').props.title).toBe('Unsubscribe from Harbour News?')
  expect(sent).toEqual([])
  await page.press(page.all('Button').find((one) => one.children.includes('Unsubscribe'))!)
  expect(sent).toEqual([{ message: 'm7' }])
})
