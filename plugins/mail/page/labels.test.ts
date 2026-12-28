import { expect, test } from 'vitest'
import { frame, list, mail, open, row } from './testkit.ts'

const labels = ['Bills', 'Harbour', 'Trips'].map((name, id) => ({ id, keyword: name.toLowerCase(), name, colour: 'teal', hidden: false }))
const made = { id: 9, keyword: 'boats', name: 'Boats', colour: 'blue', hidden: false }
const some = { frame: { ...frame, labels }, open: { ...open, labels: ['trips'] } }
const deeds = (page: Awaited<ReturnType<typeof mail>>) => page.visits.filter((visit) => visit.path === '/do').map((visit) => visit.data)
const begin = async (props: object = some) => {
  const page = await mail(props, ({ path }) => (path === '/do' || path === '/labels' ? { value: made } : {}))
  await page.press(page.find('IconButton', 'Label'))
  const shown = () => page.all('ListItem').map((item) => `${item.props.title} ${item.props.checked}`).sort()
  const tick = (title: string) => page.fire(page.find('ListItem', title), 'check', !page.find('ListItem', title).props.checked)
  const done = () => page.press(page.find('Button', 'Done'))
  return { page, shown, tick, done }
}

test('several labels are ticked and take effect once, with Done', async () => {
  const { page, shown, tick, done } = await begin()
  expect(shown()).toEqual(['Bills false', 'Harbour false', 'Trips true'])
  await tick('Bills')
  await tick('Harbour')
  await tick('Trips')
  expect(deeds(page)).toEqual([])
  await done()
  expect(deeds(page)).toMatchObject([{ act: 'label', value: '+bills +harbour -trips', talks: ['5'] }])
  expect(page.all('Dialog')).toHaveLength(0)
})

test('what is ticked and unticked again changes nothing', async () => {
  const { page, tick, done } = await begin()
  await tick('Bills')
  await tick('Bills')
  await done()
  expect(deeds(page)).toEqual([])
})

test('Escape and closing the window throw the ticks away', async () => {
  const { page, tick } = await begin()
  await tick('Bills')
  await page.fire(page.find('Dialog'), 'close', null)
  expect([deeds(page), page.all('Dialog')]).toEqual([[], []])
  await page.press(page.find('IconButton', 'Label'))
  expect(page.find('ListItem', 'Bills').props.checked).toBe(false)
})

test('Enter ticks the first label found, and closes when nothing is searched', async () => {
  const { page, shown } = await begin()
  await page.fire(page.find('SearchField', 'Find a label'), 'change', 'harb')
  expect(shown()).toEqual(['Harbour false'])
  await page.fire(page.find('SearchField', 'Find a label'), 'submit', 'harb')
  expect(shown()).toEqual(['Bills false', 'Harbour true', 'Trips true'])
  await page.fire(page.find('SearchField', 'Find a label'), 'submit', '')
  expect(deeds(page)).toMatchObject([{ value: '+harbour' }])
})

test('a new label takes the words searched for and is given with the ticked ones', async () => {
  const { page, tick } = await begin()
  await tick('Bills')
  await page.fire(page.find('SearchField', 'Find a label'), 'change', 'Boats')
  await page.press(page.find('Button', 'New label “Boats”'))
  expect(page.find('TextField', 'Name').props.value).toBe('Boats')
  await page.press(page.find('Button', 'Save'))
  expect(deeds(page)).toMatchObject([{ act: 'label', value: '+bills +boats' }])
})

test('a label only some of the chosen have says so and is left alone unless ticked', async () => {
  const rows = [row('5', 'Boat keys', { labels: ['trips', 'bills'] }), row('6', 'Oars', { labels: ['trips'] })]
  const page = await mail({ ...some, open: null, list: { ...list, rows } })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: '* a' })
  await page.press(page.find('IconButton', 'Label'))
  expect(page.all('ListItem').map(({ props }) => [props.title, props.checked, props.meta]).sort()).toEqual([['Bills', false, '1 of 2'], ['Harbour', false, undefined], ['Trips', true, undefined]])
})
