import { expect, test } from 'vitest'
import world from 'world-atlas/countries-50m.json'
import { fitting, middleOf, stepTo } from '../map/going.ts'
import type { Spot } from '../map/types.ts'
import { countriesOf, naming, slicing } from '../map/world.ts'

const spot = (south: number, west: number, north: number, east: number, count = 5): Spot => ({ photo: 1, file: 'f', version: '1', count, latitude: south, longitude: west, south, west, north, east })
const room = { width: 1000, height: 700 }

test('a part of the map is shown whole and in the middle', () => {
  const zoom = fitting({ south: 41, west: 5, north: 52, east: 16 }, room)

  expect(zoom).toBe(5)
  expect(middleOf({ south: -30, west: 10, north: 30, east: 20 })).toEqual([expect.closeTo(0), 15])
  expect(middleOf({ south: -90, west: -180, north: 90, east: 180 })).toEqual([expect.closeTo(0), 0])
})

test('pictures side by side are taken apart, those at one place are opened', () => {
  expect(stepTo(spot(41, 5, 52, 16), 3, room)).toBe(5)
  expect(stepTo(spot(41, 5, 52, 16), 7, room)).toBe(8)
  expect(stepTo(spot(48.2, 16.3, 48.2, 16.3), 3, room)).toBe('open')
  expect(stepTo(spot(41, 5, 52, 16, 1), 3, room)).toBe('open')
  expect(stepTo(spot(41, 5, 52, 16), 16, room)).toBe('open')
})

test('every piece of the map has its land, and the sea has none', () => {
  const slices = slicing(world)

  expect(slices(0, 0, 0).land.length).toBeGreaterThan(100)
  expect(slices(5, 17, 11).borders.length).toBeGreaterThan(0)
  expect(slices(8, 100, 150)).toEqual({ land: [], borders: [] })
})

test('countries are named in the language of the person', () => {
  const countries = countriesOf(world)
  const germany = countries.find(({ code }) => code === '276')

  expect(germany && naming('de')(germany)).toBe('Deutschland')
  expect(germany && naming('en')(germany)).toBe('Germany')
  expect(germany?.latitude).toBeCloseTo(51, 0)
  expect(countries.map(naming('de')).every((name) => name.length > 1)).toBe(true)
})

test('land across the line where the days meet stays in one piece', () => {
  const russia = countriesOf(world).find(({ code }) => code === '643')
  const fiji = countriesOf(world).find(({ code }) => code === '242')
  expect(russia?.longitude).toBeGreaterThan(80)
  expect(russia?.longitude).toBeLessThan(110)
  expect(fiji?.width).toBeLessThan(5)

  const flat = slicing(world)(0, 0, 0).land.flatMap((ring) => ring.slice(1).map(([x, y], at) => ({ wide: Math.abs(x - (ring[at]?.[0] ?? x)), y })))
  expect(flat.filter(({ wide, y }) => wide > 2000 && y > 200 && y < 3500)).toEqual([])
})
