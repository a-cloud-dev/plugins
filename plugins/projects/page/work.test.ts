import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { board, frame } from './samples.ts'

test('the keys can be turned off, sending and closing by key stay', async () => {
  const work = { assigned: [], recent: [], due: [], waiting: [] }
  const page = await openPage({ view: 'YourWork', data: { frame, work, names: {} }, visit: () => ({}) })
  await page.fire(page.find('Menu', 'More'), 'choose', 'keys')
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/keys', data: { on: false, back: '/' } })
  page.close()

  const keysOf = async (keys: boolean) => {
    const shown = await openPage({ view: 'ProjectBoard', data: { ...board, frame: { ...frame, keys } } })
    const found = shown.all('Hotkey').map((key) => key.props.keys)
    shown.close()
    return found
  }
  expect(await keysOf(true)).toEqual(expect.arrayContaining(['j', 'c', '/', '.', 'g w']))
  expect((await keysOf(false)).filter((key) => key !== 'escape' && !key.includes('enter'))).toEqual([])
})

test('without a project the first button makes one, with example issues if wanted', async () => {
  const data = { frame: { ...frame, projects: [] }, work: { assigned: [], recent: [], due: [], waiting: [] }, names: { types: [], statuses: [] } }
  const page = await openPage({ view: 'YourWork', data })
  const shown = () => page.all('Dialog').filter((dialog) => dialog.props.open).map((dialog) => dialog.props.title)
  await page.press(page.find('NavAction', 'Create project'))
  expect(shown()).toEqual(['Create project'])
  expect(page.find('TextField', 'Name').props.value).toBe('')
  await page.fire(page.find('Dialog', 'Create project'), 'close', null)
  expect(shown()).toEqual([])
  await page.press(page.find('Button', 'Start with example issues'))
  await page.fire(page.all('Form').at(-1)!, 'submit', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/projects', data: { name: 'Example project', key: 'EXAM', examples: true } })
  page.close()
})
