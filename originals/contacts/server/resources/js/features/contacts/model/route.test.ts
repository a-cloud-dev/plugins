import { describe, expect, it } from 'vitest'
import { hrefOf, listView, viewOf, type ContactsView } from './route'

const VIEWS: ContactsView[] = [
  listView(),
  listView({ label: 'Family & friends', book: 'b' }),
  listView({ q: 'ada berg', offset: 200 }),
  { kind: 'detail', book: 'b', uid: 'u1' },
  { kind: 'edit', book: 'b', uid: 'u1' },
  { kind: 'new', book: null },
  { kind: 'merge', book: 'b' },
  { kind: 'import', book: null },
]

describe('contacts route', () => {
  it('round trips every view through its address', () => {
    for (const view of VIEWS) expect(viewOf(hrefOf(view))).toEqual(view)
  })

  it('falls back to the list for unknown parameters', () => {
    expect(viewOf('/contacts?mode=edit')).toEqual(listView())
  })
})
