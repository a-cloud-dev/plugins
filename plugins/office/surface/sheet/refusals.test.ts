import { expect, test } from 'vitest'
import { refusal } from './refusals.ts'

test('a reason of the engine is told in the language of the reader', () => {
  const [english, german] = refusal('command `cell.set` is not available right now: The sheet is protected and read-only')
  expect(english).toMatch(/^The sheet is protected\. Unprotect it/)
  expect(german).toMatch(/^Das Blatt ist geschützt\. Hebe den Schutz/)
  expect(refusal('The password you supplied is not correct.')[1]).toBe('Das Passwort stimmt nicht.')
})

test('an unknown reason is still said in German words', () => {
  const [english, german] = refusal('Something quite new')
  expect(english).toBe('Something quite new')
  expect(german).not.toContain('Something')
  expect(german.length).toBeGreaterThan(5)
})
