import { expect, test } from 'vitest'
import { doc, frame, mail, open } from './testkit.ts'

test('the window for writing has its tools at the foot and a clip with a name', async () => {
  const page = await mail({ frame: { ...frame } })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'c' })
  expect(page.all('DockWindow')).toHaveLength(1)
  expect([page.find('RichText').props.tools, page.find('FileField').props.label]).toEqual(['below', 'Attach files'])
})

test('an answer below the mail has the tools under the text and one button for files', async () => {
  const page = await mail({ open })
  await page.fire(page.find('WhenVisible'), 'visible', null)
  await page.press(page.find('Button', 'Reply'))
  expect(page.all('DockWindow')).toHaveLength(0)
  expect([page.find('RichText').props.tools, page.find('FileField').props.label]).toEqual(['below', 'Attach files'])
})

test('a file of a draft goes away with its cross', async () => {
  const files = [{ message: 'm3', index: 1, name: 'plan.pdf', size: 900 }, { message: 'm3', index: 2, name: 'map.png', size: 400 }]
  const draft = { draft: '3', line: 'l', from: 'ada@example.com', to: [], cc: [], bcc: [], subject: 'Rowing', body: doc('At six.'), quote: { message: '', forward: false, answers: '' }, files, talk: '5' }
  const page = await mail({ compose: '3' }, (visit) => (visit.path === '/drafts/3' ? { value: draft } : {}))
  await page.fire(page.find('Attachments'), 'remove', 'm3-1')
  expect(page.find('Attachments').props.files.map(({ name }) => name)).toEqual(['map.png'])
})
