import { expect, test } from 'vitest'
import { openPage } from '@a-cloud/ui/testing'
import './index.tsx'

const frame = { south: 41, west: 5, north: 52, east: 16, zoom: 5 }
const spot = { photo: 4, file: 'f4', version: '1', count: 2, latitude: 48, longitude: 11, south: 48, west: 11, north: 48, east: 11 }
const sources = [{ id: 7, name: 'Trip', walked: true, folder: '12', writable: true, recent: false }]
const data = { frame, all: frame, spots: [spot], towns: [], here: 2, unplaced: 3, sources, albums: [], faces: false, view: 'm1' }

test('moving the map asks for what is there now, and only the pictures shown are handed over', async () => {
  const page = await openPage({ view: 'Map', data })
  const surface = page.find('Surface')

  expect(surface.props.files).toEqual({ 4: '4' })
  expect(surface.props.data).toMatchObject({ here: 2, note: '3 pictures without a place' })
  await page.fire(surface, 'message', { type: 'moved', data: frame })
  expect(page.visits).toEqual([{ method: 'post', path: '/map', background: true, data: { frame, w: 'm1' } }])
  await page.fire(page.find('Surface'), 'message', { type: 'open', data: [48, 11, 48, 11] })
  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/map/pictures', data: { area: '48,11,48,11' } })
  page.close()
})

test('without any place the page says why there is no map', async () => {
  const page = await openPage({ view: 'Map', data: { ...data, all: null, frame: null, spots: [] } })

  expect(page.all('Surface')).toHaveLength(0)
  expect(page.find('Empty').props.title).toBe('Nothing on the map yet')
  page.close()
})

test('a part of the map is named after the place in it', async () => {
  const work = { waiting: 0, odd: 0, looking: false }
  const page = await openPage({ view: 'Timeline', data: { lens: 'area', query: '48,11,48,11', around: { english: 'Munich, Bavaria', german: 'München, Bayern' }, days: [], total: 0, sources, work } })

  expect(page.find('AppHeader').props.title).toBe('Around Munich')
  page.close()
})
