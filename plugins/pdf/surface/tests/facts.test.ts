import { expect, test } from 'vitest'
import { isProtected, isSigned, isWhole } from '../core/facts.ts'

const bytesOf = (text: string) => new TextEncoder().encode(text)

test('a file that ends as it should is whole', () => {
  expect(isWhole(bytesOf(`%PDF-1.7 ${'x'.repeat(5000)} startxref 12 %%EOF\n`))).toBe(true)
})

test('a file cut off in the middle is not', () => {
  expect(isWhole(bytesOf(`%PDF-1.7 %%EOF ${'x'.repeat(5000)}`))).toBe(false)
})

test('a signature is seen before anything is changed', () => {
  expect(isSigned(bytesOf('BB /ByteRang /ByteRange [0 1 2 3]'))).toBe(true)
  expect(isSigned(bytesOf('Bytes in a Range'))).toBe(false)
})

test('a protection is seen before anything is asked of the file', () => {
  expect(isProtected(bytesOf('trailer << /Encrypt 9 0 R /Size 10 >>'))).toBe(true)
  expect(isProtected(bytesOf('trailer << /Size 10 >>'))).toBe(false)
})
