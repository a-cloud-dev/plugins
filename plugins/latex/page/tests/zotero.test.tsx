import type { Json } from '@a-cloud/ui'
import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { shelvesIn } from '../screens/shelving.ts'
import '../index.tsx'

const desk = { id: 7, title: 'Harbour', main: 'main.tex', role: 'edit', me: 'user:1', entries: [], remarks: [], saved: 0, left_out: 0, past: [], has_zotero: true }
const shelves = [{ source: 'users/12', name: '', inside: false }, { source: 'users/12/collections/ABCD2345', name: 'Tides', inside: true }]
const open = async (shown: Json, more: Record<string, Json | boolean> = {}) => {
  const page = await openPage({ view: 'Desk', data: { ...desk, ...more }, visit: ({ path, method }) => (path === '/projects/7/zotero' ? { value: method === 'get' ? shown : { fresh: [], missing: 6, names: ['Chart.pdf', 'Ask the pilot'] } } : {}) })
  return page
}

test('an answer about lists is taken only in the known form', () => {
  expect(shelvesIn({ shelves: [4, { source: 'users/1' }], at: 3 })).toEqual({ hasKey: false, isRefused: false, isCut: false, source: '', name: '', at: null, shelves: [{ source: '', name: '', inside: false }, { source: 'users/1', name: '', inside: false }] })
})

test('without a key one is asked for, and it goes only to the own server', async () => {
  const page = await open({ has_key: false })
  await page.fileBar().press('zotero')
  await page.fire(page.find('TextField', 'Your key for Zotero'), 'change', 'abc')
  await page.press(page.find('Button', 'Keep the key'))
  expect(page.visits.find(({ method }) => method === 'put')).toMatchObject({ path: '/projects/7/zotero', data: { key: 'abc' } })
  page.close()
})

test('a list is chosen and fetched', async () => {
  const page = await open({ has_key: true, shelves })
  await page.fileBar().press('zotero')
  await page.fire(page.find('Select', 'List'), 'change', 'users/12/collections/ABCD2345')
  await page.press(page.find('Button', 'Fetch the list'))
  expect(page.visits.find(({ method }) => method === 'post')).toMatchObject({ path: '/projects/7/zotero', data: { source: 'users/12/collections/ABCD2345', name: 'Tides' } })
  await expect.poll(() => JSON.stringify(page.all('Text'))).toContain('zotero.bib is up to date')
  expect(JSON.stringify(page.all('Text'))).toMatch(/no source for 6 of them.*Chart\.pdf, Ask the pilot …/)
  page.close()
})

test('where it is not allowed nothing of it stands there', async () => {
  const page = await open(null, { has_zotero: false })
  expect(JSON.stringify(page.find('FileBar').props)).not.toContain('Zotero')
  page.close()
})
