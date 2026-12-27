import type { ReactNode } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { expect, test, vi } from 'vitest'
import { Drafts } from '../core/drafts.ts'
import { Store } from '../core/store.ts'
import { Foot } from '../pdf/Foot.tsx'
import { HostContext, newFrame, type Host } from '../pdf/host.ts'
import { isAdding, Organise } from '../pdf/Organise.tsx'
import { Annotations } from '../pdf/layers/Annotations.tsx'
import { BlackDialog } from '../pdf/panels/RedactPanel.tsx'
import { choicesHere } from '../pdf/ContextMenu.tsx'
import type { Chosen } from '../pdf/model.ts'

vi.stubGlobal('innerWidth', 375)

const sheet = { width: 595, height: 842, label: null, turned: 0 }

function hostWith({ sheets = [] as number[], chosen = null as Chosen | null, writable = true, pages = 3 } = {}): Host {
  const frame = newFrame({ signature: null, stamps: [], habits: {}, page: 0 })
  frame.set({ sheets: new Set(sheets) })
  const view = { pages: Array.from({ length: pages }, () => sheet), comments: [], links: [], bookmarks: [], attachments: [], fields: [], state: null }
  const session = { store: new Store({ view, chosen, stamps: new Map(), every: 0 }), drafts: new Drafts(), stampOf: () => 0 }
  const saving = { made: new Store({ here: false, waiting: null, given: null }) }
  return { session, saving, frame, file: { writable } } as unknown as Host
}

const drawn = (host: Host, children: ReactNode): string => renderToStaticMarkup(<HostContext value={host}>{children}</HostContext>)
const namesIn = (page: string): string[] => [...page.matchAll(/<button[^>]*aria-label="([^"]*)"/g)].map((found) => found[1] ?? '')

test('the pages have no second bar: what one does with them stands in the panel on the left', () => {
  const page = drawn(hostWith({ sheets: [0, 2] }), <Organise isNarrow={false} />)

  expect(page).not.toContain('role="toolbar"')
  for (const word of ['Rotate left', 'Rotate right', 'Duplicate', 'Delete', 'Extract', 'Blank page', 'Split', '2 chosen']) expect(page).toContain(word)
})

const isOff = (page: string, word: string) => (page.match(/<button.*?<\/button>/g) ?? []).find((button) => button.endsWith(`>${word}</button>`))?.includes('disabled=""')

test('without a chosen page only what needs none can be pressed', () => {
  const page = drawn(hostWith(), <Organise isNarrow={false} />)

  expect(['Rotate left', 'Delete', 'Extract'].map((word) => isOff(page, word))).toEqual([true, true, true])
  expect(['Blank page', 'Split'].map((word) => isOff(page, word))).toEqual([false, false])
})

test('a file of one page cannot be split', () => {
  const splitOff = (pages: number) => isOff(drawn(hostWith({ pages }), <Organise isNarrow={false} />), 'Split')

  expect([1, 2].map(splitOff)).toEqual([true, false])
})

test('on a phone the pages have one row of tools at the foot and the panel comes when asked for', () => {
  const page = drawn(hostWith({ sheets: [1] }), <Organise isNarrow />)

  expect(page.match(/role="toolbar"/g)).toHaveLength(1)
  expect(namesIn(page).filter((name) => !name.startsWith('Page'))).toEqual(['Close', 'Rotate left', 'Rotate right', 'Duplicate', 'Delete', 'More for the pages'])
  expect(page).not.toContain('<aside')
})

test('on a phone the file has one row at the foot', () => {
  const page = drawn(hostWith(), <Foot />)

  expect(page.match(/role="toolbar"/g)).toHaveLength(1)
  expect(namesIn(page)).toEqual(['All tools', 'Add a comment', 'Highlight', 'Draw', 'Sign', 'More'])
})

test('the menu of the right button offers what fits the place', () => {
  const words = (host: Host, spot = { page: 1, x: 5, y: 5 }) => choicesHere(host, spot).map((part) => part.map((choice) => choice.words[0]))
  const chosen = { text: 'a new\nwall', parts: [] } as unknown as Chosen

  expect(words(hostWith({ chosen }))).toEqual([['Copy', 'Highlight', 'Underline', 'Strike through', 'Comment', 'Search for “a new wall”']])
  expect(words(hostWith())).toEqual([[], ['Comment here', 'Text here', 'Bookmark this page', 'Rotate this page', 'Print', 'Properties']])
  expect(words(hostWith({ writable: false }))).toEqual([[], ['Print', 'Properties']])
})

test('with a finger every tap adds a page, with the mouse only together with the key', () => {
  const press = { ctrlKey: false, metaKey: false }

  expect(isAdding({ ...press, pointerType: 'touch' })).toBe(true)
  expect(isAdding({ ...press, pointerType: 'mouse' })).toBe(false)
  expect(isAdding({ ...press, metaKey: true, pointerType: 'mouse' })).toBe(true)
})

test('redacting takes hidden words along unless somebody says no', () => {
  const page = drawn(hostWith(), <BlackDialog />)

  expect(page).toMatch(/<input type="checkbox"[^>]*checked=""/)
  expect(page).not.toContain('The words may still be in comments')
})

test('a mark for redaction covers only its own words, not what stands between them', () => {
  const host = hostWith()
  const comment = { page: 0, index: 0, kind: 'Redact', author: null, text: null, box: [10, 20, 200, 40], quads: [[150, 20, 60, 12], [10, 48, 50, 12]] }
  const { store } = host.session
  store.set({ view: { ...store.get().view, comments: [comment] as never } })
  const page = drawn(host, <Annotations page={0} scale={2} active />)

  expect([...page.matchAll(/<i class="cover" style="([^"]*)"/g)].map((found) => found[1])).toEqual(['left:280px;top:0;width:120px;height:24px', 'left:0;top:56px;width:100px;height:24px'])
})
