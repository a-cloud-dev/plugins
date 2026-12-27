/// <reference types="vite/client" />
import { expect, test } from 'vitest'
import { deCalendar as de } from './de'
import { enCalendar as en } from './en'

const files: Record<string, string> = import.meta.glob(['../../**/*.{ts,tsx}', '../../../page/suite/*.{ts,tsx}', '!./*', '!../../**/*.test.ts'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(files).join('\n')
const parts = [...source.matchAll(/`((?:cal|signal)\.[\w.]*)\$\{/g)].map((found) => found[1] ?? '')
const gaps = (texts: Record<string, string>) => Object.fromEntries(Object.entries(texts).map(([key, text]) => [key, [...text.matchAll(/\{\w+\}/g)].map(String).sort()]))

test('both languages have the same texts with the same gaps', () => {
  expect(gaps(de)).toEqual(gaps(en))
})

test('every text is used somewhere', () => {
  expect(Object.keys(en).filter((key) => !source.includes(`'${key}'`) && !parts.some((part) => key.startsWith(part)))).toEqual([])
})
