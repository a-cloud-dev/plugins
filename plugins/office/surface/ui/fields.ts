import type { Words } from '../core/words.ts'
import type { Field, FormSpec } from './FormDialog.tsx'

export type Choices = readonly (readonly [string, Words])[]

export const text = (key: string, words: Words, more: Partial<Extract<Field, { type: 'text' }>> = {}): Field => ({ key, words, type: 'text', ...more })
export const check = (key: string, words: Words, more: { section?: Words } = {}): Field => ({ key, words, type: 'check', ...more })
export const choice = (key: string, words: Words, options: Choices, more: { section?: Words } = {}): Field => ({ key, words, type: 'choice', options, ...more })
export const amount = (key: string, words: Words, more: Partial<Extract<Field, { type: 'number' }>> = {}): Field => ({ key, words, type: 'number', unit: 'plain', ...more })

export const same = (names: readonly string[]): Choices => names.map((name) => [name, [name, name]])

export const said = (words: Words, note: Words): FormSpec => ({ words, note, start: {}, fields: [], done: () => Promise.resolve(null) })
