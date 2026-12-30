import { expect, test } from 'vitest'
import { signOf } from '../ui/signs.ts'

test('each kind of file has a sign of its own', () => {
  const icons = ['main.tex', 'refs.bib', 'own.sty', 'quay.PNG', 'plan.svg', 'a.pdf', 'tides.csv', 'run.py', 'README.md'].map((path) => signOf(path).icon)
  expect(new Set(icons).size).toBe(icons.length)
})

test('a file is known by its last ending and by its name', () => {
  expect(signOf('old.tex/quay.jpeg').icon).toBe('picture')
  expect(signOf('build/Makefile').icon).toBe('code')
  expect([signOf('notes').icon, signOf('a.unknown').icon, signOf('constructor').icon]).toEqual(['file', 'file', 'file'])
})
