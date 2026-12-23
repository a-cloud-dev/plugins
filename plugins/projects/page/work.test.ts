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
