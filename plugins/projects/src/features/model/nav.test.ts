import { readFileSync } from 'node:fs'
import { router } from '@inertiajs/react'
import { afterEach, expect, it, vi } from 'vitest'
import { PAGE_DATA, reload } from './nav'

const ADDRESS_STATE = ['query', 'archived']

afterEach(() => vi.restoreAllMocks())

it('reloads the data of every project page after a change', () => {
  const routes = readFileSync('../crates/api/routes.toml', 'utf8')
  const pages = [...routes.matchAll(/^"GET \/projects[^\n]*props = "([^";]*)/gm)]
  const names = pages.flatMap(([, props = '']) => [...props.matchAll(/(\w+):/g)].map(([, name = '']) => name))
  expect(pages.length).toBeGreaterThan(10)
  expect(names.filter((name) => !ADDRESS_STATE.includes(name) && !PAGE_DATA.includes(name))).toEqual([])
})

it('asks the server for the board, the backlog and what the caller adds', () => {
  const visit = vi.spyOn(router, 'reload').mockImplementation(() => undefined)
  reload('extra')
  expect(visit.mock.calls[0]?.[0]?.only).toEqual(expect.arrayContaining(['board', 'backlog', 'extra']))
})
