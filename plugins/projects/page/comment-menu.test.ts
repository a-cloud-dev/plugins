import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame, panel, project } from './samples.ts'

const remark = (id: number, authorId: string, authorName: string) => ({ id, authorId, authorName, body: { type: 'doc', content: [] }, bodyText: '', createdAt: 1803891700 + id, editedAt: null, audience: null, answersId: null, reactions: [] })
const comments = [remark(3, 'maya', 'Maya'), remark(4, 'jonas', 'Jonas')]
const opened = (role: number) => openPage({ view: 'ProjectIssue', data: { frame, project: { ...project, role }, panel: { ...panel, project: { ...project, role }, detail: { ...panel.detail, comments } } }, visit: () => ({}) })

type Page = Awaited<ReturnType<typeof opened>>

const menus = (page: Page) => page.all('Menu').filter((menu) => menu.props.label.startsWith('More: '))
const offered = (page: Page) => Object.fromEntries(menus(page).map((menu) => [menu.props.label, menu.props.items.map((item) => item.label)]))

test('a comment keeps editing and deleting in its menu, each for whom it is allowed', async () => {
  const admin = await opened(3)
  expect(offered(admin)).toEqual({ 'More: Maya': ['Edit', 'Delete'], 'More: Jonas': ['Delete'] })
  expect(admin.all('IconButton').filter((button) => button.props.icon === 'trash')).toEqual([])
  admin.close()
  const member = await opened(2)
  expect(offered(member)).toEqual({ 'More: Maya': ['Edit', 'Delete'] })
  member.close()
})

test('deleting from the menu asks first, editing opens the text', async () => {
  const page = await opened(3)
  const menu = () => page.find('Menu', 'More: Maya')
  await page.fire(menu(), 'choose', 'delete')
  expect(page.visits.filter((visit) => visit.method === 'delete')).toEqual([])
  const question = page.all('Dialog').find((dialog) => dialog.props.title === 'Delete the comment of Maya')
  expect(question?.props.open).toBe(true)
  await page.press(page.all('Button').find((button) => button.children.join('') === 'Delete')!)
  expect(page.visits.at(-1)).toMatchObject({ method: 'delete', path: '/comments/3' })
  const isTyping = () => page.all('RichText').some((text) => text.props.label === 'Edit comment' && text.props.autoFocus)
  expect(isTyping()).toBe(false)
  await page.fire(menu(), 'choose', 'edit')
  expect(isTyping()).toBe(true)
  page.close()
})
