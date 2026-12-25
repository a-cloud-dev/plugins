import { openPage, type Reply } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { detail, frame, panel, project } from './samples.ts'

const text = (words: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: words }] }] })

function failing(errors: Record<string, string>) {
  const state = { broken: true }
  const visit = ({ method }: { method: string }): Reply => (method !== 'get' && state.broken ? { errors } : {})
  const open = () => openPage({ view: 'ProjectIssue', data: { frame, project, panel: { ...panel, detail: { ...detail, description: text('Old') } } }, visit })
  return { state, open }
}

type Page = Awaited<ReturnType<typeof openPage>>
const rich = (page: Page, label: string) => page.all('RichText').find((node) => node.events.includes('save') && node.props.label === label)!
const told = (page: Page) => page.all('Callout').map((node) => node.children.join(''))

test('a comment that did not reach the server stays in its field until it is saved', async () => {
  const { state, open } = failing({ visit: 'failed 0' })
  const page = await open()

  await page.fire(rich(page, 'Add a comment'), 'save', text('Long thoughts'))
  expect(rich(page, 'Add a comment').props.value).toEqual(text('Long thoughts'))
  expect(told(page)).toContain('No answer from the server. Please try again.')

  state.broken = false
  await page.fire(rich(page, 'Add a comment'), 'save', text('Long thoughts'))
  expect(rich(page, 'Add a comment').props.value).toBeNull()
  expect(told(page)).toEqual([])
  page.close()
})

test('a description that could not be saved stays and is not taken for the words of somebody else', async () => {
  const { state, open } = failing({ visit: 'failed 500' })
  const page = await open()

  await page.fire(rich(page, 'Description'), 'save', text('New'))
  expect(rich(page, 'Description').props.value).toEqual(text('New'))
  expect(told(page)).toContain('Something went wrong on the server. Please try again.')

  state.broken = false
  await page.fire(rich(page, 'Description'), 'save', text('Newer'))
  expect(page.all('Dialog').filter((node) => node.props.title === 'The description was changed meanwhile')).toEqual([])
  expect(page.visits.at(-1)?.data).toMatchObject({ patch: { description: text('Newer') } })
  page.close()
})

test('a refusal keeps the words of the server', async () => {
  const page = await failing({ body: 'This comment is too long.' }).open()
  await page.fire(rich(page, 'Add a comment'), 'save', text('Long thoughts'))
  expect(told(page)).toContain('This comment is too long.')
  page.close()
})

test('a new title that could not be saved is still there', async () => {
  const page = await failing({ visit: 'failed 0' }).open()
  await page.fire(page.find('TitleField', 'Summary'), 'commit', 'Paint the pier blue')
  expect(page.find('TitleField', 'Summary').props.value).toBe('Paint the pier blue')
  expect(told(page)).toContain('No answer from the server. Please try again.')
  page.close()
})
