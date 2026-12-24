import { expect, test } from 'vitest'
import { signaturesOf } from '../core/signatures.ts'
import { SIGNED as FILE } from './signed.ts'

const bytesOf = (text: string) => new TextEncoder().encode(text)
const joined = (...parts: Uint8Array[]) => new Uint8Array(parts.flatMap((part) => [...part]))
const changed = (from: string, to: string) => {
  const text = new TextDecoder('latin1').decode(FILE).replace(from, to)
  return Uint8Array.from(text, (sign) => sign.charCodeAt(0))
}

test('who signed, when, why and where is read from the file', () => {
  expect(signaturesOf(FILE, false)).toMatchObject([{ name: 'Ada Beispiel', issuer: 'Erfundene Prüfstelle 1', at: "D:20261124103000+01'00'", reason: 'Ich stimme (ganz) zu', place: 'München', stamp: false, kind: 'whole' }])
})

test('what was added after the signature is noticed', () => {
  expect(signaturesOf(joined(FILE, bytesOf('\n')), false)[0]?.kind).toBe('whole')
  expect(signaturesOf(joined(FILE, bytesOf('9 0 obj << >> endobj')), false)[0]?.kind).toBe('later')
})

test('a range that leaves out more than the signature is odd', () => {
  const [, first] = /ByteRange \[0 (\d+)/.exec(new TextDecoder('latin1').decode(FILE)) ?? []
  const less = String(Number(first) - 20).padStart(10, '0')
  expect(signaturesOf(changed(`[0 ${first}`, `[0 ${less}`), false)[0]).toMatchObject({ kind: 'odd', name: null })
  expect(signaturesOf(changed(`[0 ${first}`, `[9 ${first}`), false)[0]?.kind).toBe('odd')
})

test('a protected file tells only what stands in the certificate', () => {
  expect(signaturesOf(FILE, true)[0]).toMatchObject({ name: 'Ada Beispiel', reason: null, at: null })
})

test('broken bytes never stop the reading', () => {
  for (let at = 0; at < FILE.length; at += 37) signaturesOf(FILE.map((byte, place) => (place === at ? 0xff : byte)), false)
  expect(signaturesOf(FILE.subarray(0, 2500), false).every(({ kind }) => kind === 'odd')).toBe(true)
  expect(signaturesOf(bytesOf('/ByteRange [0 1 2 3]'), false)).toHaveLength(1)
  expect(signaturesOf(bytesOf('nothing'), false)).toEqual([])
})
