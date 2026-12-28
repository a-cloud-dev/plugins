import { expect, test } from 'vitest'
import type { Version } from './types.ts'
import { before, toVersion } from './versions.ts'

const version = (number: number): Version => ({ number, title: '', author: { id: '1', name: 'Ada' }, with: [], created_at: '2026-01-01T00:00:00Z', restored: null, imported: false, origin: null, summary: '' })
const versions = [version(5), version(3), version(1)]

test('changes are shown against the version before, also when one between was deleted', () => {
  expect(before(versions, 5)).toBe(3)
  expect(toVersion(7, versions, 5, true)).toBe('/pages/7/history?from=3&to=5')
  expect(toVersion(7, versions, 5, false)).toBe('/pages/7/history?show=5')
})

test('the first version has nothing to be compared with', () => {
  expect(toVersion(7, versions, 1, true)).toBe('/pages/7/history?show=1')
})
