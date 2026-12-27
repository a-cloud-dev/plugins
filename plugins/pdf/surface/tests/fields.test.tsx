import { renderToStaticMarkup } from 'react-dom/server'
import { expect, test } from 'vitest'
import { Drafts } from '../core/drafts.ts'
import { Store } from '../core/store.ts'
import { LocaleContext } from '../core/words.ts'
import { HostContext, type Host } from '../pdf/host.ts'
import { Fields } from '../pdf/layers/Fields.tsx'
import type { Field } from '../pdf/model.ts'

const place = { place: 0, page: 0, box: [10, 10, 200, 20] as const, on: null, chosen: false, hidden: false, round: false }
const field = (parts: Partial<Field>) => ({ name: 'Feld', kind: 'text', signed: false, value: [], reads: null, rule: null, works: null, script: false, hint: null, places: [place], options: [], most: null, color: null, readOnly: false, needed: false, manyLines: false, secret: false, editable: false, several: false, comb: false, ...parts }) as Field
const options = ['Bern', 'Wien', 'Graz'].map((name) => ({ value: name.toLowerCase(), name }))

function drawn(...fields: Field[]): string {
  return drawnWith('select', ...fields)
}

function drawnWith(tool: string, ...fields: Field[]): string {
  const allows = { fill: true }
  const session = { store: new Store({ view: { fields, comments: [], state: { allows } } }), drafts: new Drafts() }
  const host = { session, file: { writable: true }, frame: new Store({ tool, panel: null }) } as unknown as Host
  return renderToStaticMarkup(
    <LocaleContext value="de">
      <HostContext value={host}>
        <Fields page={0} scale={1} />
      </HostContext>
    </LocaleContext>,
  )
}

test('a list with several answers is drawn with all of them chosen', () => {
  const page = drawn(field({ kind: 'list', several: true, options, value: ['bern', 'graz'] }))

  expect(page.match(/<option[^>]*selected[^>]*>[^<]*/g)?.map((option) => option.replace(/.*>/, ''))).toEqual(['Bern', 'Graz'])
})

test('a menu names its choice once', () => {
  expect(drawn(field({ kind: 'choice', options, value: ['wien'] })).match(/<option/g)).toHaveLength(3)
  expect(drawn(field({ kind: 'choice', options, value: [] })).match(/<option/g)).toHaveLength(4)
})

test('a menu for words of ones own is a field with suggestions', () => {
  const page = drawn(field({ kind: 'choice', editable: true, options, value: ['wien'] }))

  expect(page).toMatch(/<input[^>]*value="Wien"/)
  expect(page.match(/<option/g)).toHaveLength(3)
})

test('an amount reads as the form wants it', () => {
  expect(drawn(field({ value: ['1200.5'], reads: '1.200,50 €', rule: { kind: 'number', pattern: null, comma: true, least: null, most: null, decimals: 2, unit: '', ahead: false } }))).toContain('value="1.200,50 €"')
})

test('every kind of field is drawn, empty and filled', () => {
  for (const kind of ['text', 'check', 'radio', 'button', 'choice', 'list', 'signature'] as const)
    for (const value of [[], ['bern']]) for (const parts of [{}, { several: true }, { editable: true }, { manyLines: true }, { readOnly: true }]) expect(() => drawn(field({ kind, value, options, ...parts }))).not.toThrow()
})

test('the fields stay on the page while a signature is placed, but do not catch its click', () => {
  const [placing, drawing] = [drawnWith('sign', field({ value: ['Bern'] })), drawnWith('draw', field({ value: ['Bern'] }))]

  expect(placing).toContain('value="Bern"')
  expect(placing).toMatch(/class="fields"[^>]*inert/)
  expect(drawnWith('select', field({}))).not.toContain('inert')
  expect(drawing).toBe('')
})

test('fields lie on white paper, also in the dark look', () => {
  expect(drawn(field({ kind: 'check' }))).toMatch(/class="fields" style="color-scheme:light"/)
})
