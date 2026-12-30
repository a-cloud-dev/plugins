import { Text } from '@codemirror/state'
import { expect, test } from 'vitest'
import { oldLetters } from '../tex/letters.ts'
import { plainly } from '../tex/plain.ts'

const LOG = 'LaTeX Font Info:    Trying to load font information for T1+lmr on input line 116.'
const source = (...lines: string[]) => [{ path: 'main.tex', text: Text.of(lines) }]
const ASKS = '\\usepackage[T1]{fontenc}'

test('old letters are named at their line, as ß would come out as SS', () => {
  const [found] = oldLetters(source('\\documentclass{article}', ASKS, 'größere'), LOG)
  expect(found).toMatchObject({ level: 'error', path: 'main.tex', line: 2 })
  expect(found && plainly(found)?.[0]).toContain('ß')
})

test('nothing is said where nothing goes wrong', () => {
  expect(oldLetters(source(ASKS, 'plain words, Häfen'), LOG)).toEqual([])
  expect(oldLetters(source(`% ${ASKS}`, 'größere'), LOG)).toEqual([])
  expect(oldLetters(source(ASKS, 'größere'), 'LaTeX Font Info:    Trying to load font information for TU+lmr on input line 116.')).toEqual([])
})
