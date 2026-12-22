import { expect, test } from 'vitest'
import { creations } from './create'

test('New offers each Office format once, even without calling enabled', () => {
  for (const calls of [false, true]) {
    const ids = creations(calls).map((entry) => entry.id)
    expect(ids.slice(0, 3)).toEqual(['document', 'spreadsheet', 'presentation'])
    expect(new Set(ids).size).toBe(ids.length)
  }
})

test('New respects disabled apps and covers every suite app', () => {
  const all = creations(true).map((entry) => entry.id)
  expect(all).toEqual(['document', 'spreadsheet', 'presentation', 'mail', 'chat', 'meeting', 'event', 'wiki', 'contact', 'issue'])
  const filtered = creations(true, ['mail', 'wiki', 'projects']).map((entry) => entry.id)
  expect(filtered).not.toContain('mail')
  expect(filtered).not.toContain('wiki')
  expect(filtered).not.toContain('issue')
})
