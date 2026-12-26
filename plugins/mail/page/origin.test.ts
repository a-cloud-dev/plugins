import { expect, test } from 'vitest'
import { body, mail, message, open } from './testkit.ts'

const real = { from: 'example.com', mailed: 'post.example.com', signed: 'example.com', forged: false, open: false }
const said = (page: Awaited<ReturnType<typeof mail>>) => page.all('Text').map((one) => one.children.join('')).join('|')
const facts = (page: Awaited<ReturnType<typeof mail>>) => {
  const area = page.all('Surface').find((one) => one.props.name === 'letters')
  if (!area) throw new Error('no head')
  return page.fire(area, 'message', { type: 'facts' })
}
const shown = (changes: object, locale = 'en') =>
  mail({ open: { ...open, messages: [{ ...message, body: { ...body, invitation: 0, origin: { ...real, ...changes } } }] } }, () => ({ value: { missing: true, event: null } }), locale)

test('the details say who sent and who signed a message', async () => {
  const page = await shown({})
  expect(said(page)).not.toContain('Sent by')
  await facts(page)
  expect(said(page)).toContain('Sent by: post.example.com')
  expect(said(page)).toContain('Signed by: example.com')
  expect(said(page)).not.toContain('Not confirmed')
})

test('a message nobody vouches for says so in its details', async () => {
  const page = await shown({ mailed: '', signed: '', open: true }, 'de')
  await facts(page)
  expect(said(page)).toContain('Nicht bestätigt')
})

test('a forged message warns before its words and offers no invitation', async () => {
  const page = await shown({ mailed: '', signed: '', forged: true, open: true })
  expect(page.find('Callout', 'This message is probably not from example.com').props).toMatchObject({ tone: 'danger' })
  expect(said(page)).not.toContain('Invitation')
})

test('every new message of a conversation stays open once it counts as read', async () => {
  const two = [{ ...message, id: '71', read: false, body }, { ...message, id: '72', read: false, body }]
  const page = await mail({ open: { ...open, messages: two } })
  expect(page.visits.filter((one) => one.method === 'get').at(-1)?.path).toContain('show=71')
})
