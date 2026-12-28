import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame, panel, project } from './samples.ts'

const remark = (id: number, authorId: string, authorName: string) => ({ id, authorId, authorName, body: { type: 'doc', content: [] }, bodyText: '', createdAt: 1803891700 + id, editedAt: null, audience: null, answersId: null, reactions: [] })
const comments = [remark(3, 'maya', 'Maya'), remark(4, 'jonas', 'Jonas')]
const opened = (role: number) => openPage({ view: 'ProjectIssue', data: { frame, project: { ...project, role }, panel: { ...panel, project: { ...project, role }, detail: { ...panel.detail, comments } } }, visit: () => ({}) })

type Page = Awaited<ReturnType<typeof opened>>

const by = (page: Page, author: string) => page.all('Comment').find((comment) => comment.props.author === author)!
const offered = (page: Page) => Object.fromEntries(page.all('Comment').map(({ props }) => [props.author, props.actions?.map((action) => action.label)]))

test('a comment offers editing and deleting, each for whom it is allowed', async () => {
  const admin = await opened(3)
  expect(offered(admin)).toEqual({ Maya: ['Edit', 'Delete'], Jonas: ['Delete'] })
  admin.close()
  const member = await opened(2)
  expect(offered(member)).toEqual({ Maya: ['Edit', 'Delete'], Jonas: [] })
  member.close()
})

test('deleting asks first, editing opens the text', async () => {
  const page = await opened(3)
  await page.fire(by(page, 'Maya'), 'action', 'delete')
  expect(page.visits.filter((visit) => visit.method === 'delete')).toEqual([])
  const question = page.all('Dialog').find((dialog) => dialog.props.title === 'Delete the comment of Maya')
  expect(question?.props.open).toBe(true)
  await page.press(page.all('Button').find((button) => button.children.join('') === 'Delete')!)
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/comments/3' })
  const isTyping = () => page.all('RichText').some((text) => text.props.label === 'Edit comment' && text.props.autoFocus)
  expect(isTyping()).toBe(false)
  await page.fire(by(page, 'Maya'), 'action', 'edit')
  expect(isTyping()).toBe(true)
  page.close()
})
