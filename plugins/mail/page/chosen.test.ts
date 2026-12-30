import { expect, test } from 'vitest'
import { found, list, mail, message, open, row } from './testkit.ts'

test('a phone shows only the tabs above the list, and the bar of the chosen in their place', async () => {
  const page = await mail({ tabs: [{ name: 'promotions', unread: 2 }] })
  expect(page.all('ToggleChip')).toHaveLength(1)
  await page.resize(true)
  expect([page.all('Tabs').length, page.all('ToggleChip').length, page.all('Button').filter((one) => one.children.includes('Select all')).length]).toEqual([1, 0, 0])
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'choose', data: { id: '5' } })
  expect(page.find('SelectionBar').props.count).toBe(1)
  await page.fire(page.find('SelectionBar'), 'clear', null)
  expect(page.find('SelectionBar').props.count).toBe(0)
})

test('chosen mails stand in the bar of the kit, which can choose all that are listed', async () => {
  const page = await mail({}, () => ({ value: {} }))
  expect(page.find('SelectionBar').props.count).toBe(0)
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'choose', data: { id: '5' } })
  expect(page.find('SelectionBar').props).toMatchObject({ count: 1, total: 2 })
  await page.fire(page.find('SelectionBar'), 'all', null)
  expect(page.find('SelectionBar').props.count).toBe(2)
  await page.press(page.find('IconButton', 'Archive'))
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'archive', talks: ['5', '6'] } })
  expect(page.find('SelectionBar').props.count).toBe(0)
})

test('the menu of chosen mails offers only the star that changes something', async () => {
  const page = await mail({ list: { rows: [row('5', 'Boat keys', { starred: true }), row('6', 'Dinner')], next: null } })
  const choose = (id: string) => page.fire(page.find('Surface', 'Messages'), 'message', { type: 'choose', data: { id } })
  const stars = () => page.all('Menu').flatMap((menu) => menu.props.items.map((item) => item.id)).filter((id) => id.endsWith('star'))
  await choose('5')
  expect(stars()).toEqual(['unstar'])
  await choose('6')
  expect(stars()).toEqual(['star', 'unstar'])
  await choose('5')
  expect(stars()).toEqual(['star'])
})

test('a key asks for a label without choosing a mail or moving the list', async () => {
  const page = await mail({ tabs: [{ name: 'promotions', unread: 2 }] })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'lead', data: '' })
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: 'l' })
  expect(page.find('Dialog').props.title).toBe('Label')
  expect([page.all('Tabs').length, page.find('SelectionBar').props.count]).toEqual([1, 0])
})

test('changing everything tells why it stopped', async () => {
  const page = await mail({ list: { ...list, next: 'more' } }, (visit) => (visit.path === '/everything' ? { errors: { call: 'Too many requests' } } : {}))
  await page.press(page.find('Button', 'Select all'))
  const menu = page.all('Menu').find((one) => (one.props.items as { id: string }[]).map(({ id }) => id).join() === 'read,archive,trash')
  if (!menu) throw new Error('no menu')
  await page.fire(menu, 'choose', 'read')
  expect(page.find('Toast').props.message).toBe('Too many requests')
})

test('changing everything says how many were done before a page was refused', async () => {
  let asked = 0
  const page = await mail({ query: 'boat', list: { ...list, next: 'more' } }, (visit) => {
    if (visit.path !== '/everything') return {}
    asked += 1
    return asked === 1 ? { value: { changed: 100, next: 'two' } } : { errors: { call: 'Too many requests' } }
  })
  await page.press(page.find('Button', 'Select all'))
  await page.fire(page.find('Menu', 'Everything in this list'), 'choose', 'archive')
  expect(page.find('Toast').props.message).toBe('Too many requests. 100 conversations changed')
})

test('a row carries the whole name of who wrote and how many files are left out', async () => {
  const tiles = [{ message: 'm5', index: 0, name: 'plan.pdf' }]
  const page = await mail({ list: { rows: [row('5', 'Boat keys', { people: ['Lena', ''], face: 'Lena Park', tiles, further: 2 })], next: null } })

  expect(page.all('Surface')[0]?.props.data).toMatchObject({ rows: [{ who: 'Lena, me', face: 'Lena Park', further: 2, tiles: [{ name: 'plan.pdf' }] }] })
})

test('the first key shows where the keyboard stands, the next one acts there', async () => {
  const page = await mail({}, (visit) => (visit.path === '/do' ? { value: {} } : {}))
  const press = (key: string) => page.fire(page.find('Surface', 'Messages'), 'message', { type: 'key', data: key })
  const shown = () => page.find('Surface', 'Messages').props.data
  expect(shown()).toMatchObject({ current: '5', led: false })

  await press('#')
  expect(found(page.visits, '/do')).toHaveLength(0)
  expect(shown()).toMatchObject({ current: '5', led: true })

  await press('j')
  await press('#')
  expect(found(page.visits, '/do')[0]).toMatchObject({ data: { act: 'trash', talks: ['6'] } })
})

test('a key acts at once on what is ticked or open', async () => {
  const answer = (visit: { path: string }) => (visit.path === '/do' ? { value: {} } : {})
  const ticked = await mail({}, answer)
  const rows = ticked.find('Surface', 'Messages')
  await ticked.fire(rows, 'message', { type: 'choose', data: { id: '6' } })
  await ticked.fire(rows, 'message', { type: 'key', data: 'e' })
  expect(found(ticked.visits, '/do')[0]).toMatchObject({ data: { act: 'archive', talks: ['6'] } })

  const opened = await mail({ open }, answer)
  await opened.fire(opened.find('Hotkey', 'Archive'), 'press', null)
  expect(found(opened.visits, '/do')[0]).toMatchObject({ data: { act: 'archive', talks: ['5'] } })
})

test('a search whose excluded words are unsure offers nothing for the whole list', async () => {
  const offered = async (unsure: boolean) => {
    const page = await mail({ query: 'from:lena -boat', list: { ...list, next: 'more', unsure } })
    await page.press(page.find('Button', 'Select all'))
    return page.all('Menu').some((one) => one.props.label === 'Everything in this list')
  }
  expect(await offered(false)).toBe(true)
  expect(await offered(true)).toBe(false)
})

test('after "Spam" on one known person the message offers to block them', async () => {
  const pressed = async (known: string[]) => {
    const page = await mail({}, (visit) => (visit.path === '/do' ? { value: { moved: [], known } } : {}))
    await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'menu', data: { id: '5', act: 'spam' } })
    return page
  }
  const page = await pressed(['lena@example.com'])
  const toast = page.all('Toast').at(-1)
  expect(toast?.props).toMatchObject({ action: 'Undo', second: 'Block' })
  if (toast) await page.fire(toast, 'second', null)
  expect(found(page.visits, '/block')[0]).toMatchObject({ data: { address: 'lena@example.com', on: true } })
  expect(page.all('Toast').at(-1)?.props.message).toContain('goes to spam from now on')
  for (const known of [[], ['lena@example.com', 'tom@example.net']]) {
    expect((await pressed(known)).all('Toast').at(-1)?.props.second).toBeUndefined()
  }
})

test('what is too much for one go says that the rest follows, and undo says what stays', async () => {
  const page = await mail({}, () => ({ value: { moved: [], rest: '1/a', whole: false } }))
  await page.fire(page.find('Surface', 'Messages'), 'message', { type: 'menu', data: { id: '5', act: 'archive' } })
  const toast = page.all('Toast').at(-1)
  expect(toast?.props.message).toBe('Conversation archived. The rest follows')
  if (toast) await page.fire(toast, 'action', null)
  expect(found(page.visits, '/undo')[0]).toMatchObject({ data: { rest: '1/a' } })
  expect(page.all('Toast').at(-1)?.props.message).toMatch(/^Undone for the newest messages/)
})
