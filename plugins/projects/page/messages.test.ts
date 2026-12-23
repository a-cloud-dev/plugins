/// <reference types="vite/client" />
import { expect, test } from 'vitest'
import { main as deMain } from './messages/de.ts'
import { setup as deSetup } from './messages/deSetup.ts'
import { tools as deTools } from './messages/deTools.ts'
import { main as enMain } from './messages/en.ts'
import { setup as enSetup } from './messages/enSetup.ts'
import { tools as enTools } from './messages/enTools.ts'

const de = { ...deMain, ...deSetup, ...deTools }
const en = { ...enMain, ...enSetup, ...enTools }
const page: Record<string, string> = import.meta.glob(['./*.{ts,tsx}', '!./*.test.ts'], { query: '?raw', import: 'default', eager: true })
const server: Record<string, string> = import.meta.glob('../src/issue/*.rs', { query: '?raw', import: 'default', eager: true })
const source = Object.values(page).join('\n')
const whole = new Set([...source.matchAll(/'(prj\.[\w.-]+)'/g)].map((found) => found[1] ?? ''))
const plural = [...source.matchAll(/plural\('(prj\.[\w.]+)'/g)].map((found) => found[1] ?? '')
const parts = [...source.matchAll(/`(prj\.[^`$]*)\$\{/g)].map((found) => found[1] ?? '')

test('both languages have the same texts with the same gaps', () => {
  const gaps = (texts: Record<string, string>) => Object.fromEntries(Object.entries(texts).map(([key, text]) => [key, [...text.matchAll(/\{\w+\}/g)].map(String).sort()]))
  expect(gaps(de)).toEqual(gaps(en))
})

test('every text used exists, and every text there is used', () => {
  expect([...whole].filter((key) => !(key in en) && !plural.includes(key))).toEqual([])
  expect(plural.filter((key) => !(`${key}.one` in en) || !(`${key}.other` in en))).toEqual([])
  expect(parts.filter((part) => !Object.keys(en).some((key) => key.startsWith(part)))).toEqual([])
  expect(Object.keys(en).filter((key) => !whole.has(key) && !plural.includes(key.replace(/\.(one|other)$/, '')) && !parts.some((part) => key.startsWith(part)))).toEqual([])
})

test('every field the history can name has a name', () => {
  const written = Object.values(server).join('\n').matchAll(/(?:\.note|history::activity)\(\s*(?:[\w.]+(?:\(\))?,\s*)?"(\w+)"/g)
  const fields = [...new Set([...written].map((found) => found[1] ?? ''))]
  expect(fields.length).toBeGreaterThan(10)
  expect(fields.filter((field) => !['created', 'flag'].includes(field) && !(`prj.activity.field.${field}` in en))).toEqual([])
})

test('an issue has one name in German', () => {
  expect(Object.entries(de).filter(([, text]) => /ticket/i.test(text))).toEqual([])
})
