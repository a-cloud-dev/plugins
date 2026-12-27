import { expect, test } from 'vitest'
import { signaturesOf } from '../core/signatures.ts'
import { checkOf } from '../core/unchanged.ts'
import { SIGNED } from './signed.ts'
import { KINDS, signedAs } from './signedAs.ts'

const checked = async (bytes: Uint8Array<ArrayBuffer>) => {
  const [first] = signaturesOf(bytes, false)
  return first ? checkOf(bytes, first) : null
}
const swapped = (bytes: Uint8Array<ArrayBuffer>, from: string, to: string) =>
  Uint8Array.from(new TextDecoder('latin1').decode(bytes).replace(from, to), (sign) => sign.charCodeAt(0))

test('every usual kind of signature is found unchanged, an outdated one stays open', async () => {
  for (const kind of KINDS) expect([kind, await checked(signedAs(kind))]).toEqual([kind, kind === 'sha1' ? 'open' : 'same'])
  expect(await checked(SIGNED)).toBe('same')
})

test('a changed amount no longer matches', async () => {
  for (const kind of KINDS) expect([kind, await checked(signedAs(kind, '900'))]).toEqual([kind, kind === 'sha1' ? 'open' : 'changed'])
  expect(await checked(swapped(SIGNED, 'Bootshaus', 'Bootshaut'))).toBe('changed')
})

test('a new digest without the key does not help', async () => {
  const forged = signedAs('rsa', '900')
  const [first] = signaturesOf(forged, false)
  const [, start = 0, end = 0, last = 0] = first?.range ?? []
  const digest = async (bytes: Uint8Array<ArrayBuffer>) => {
    const joined = Uint8Array.from([...bytes.subarray(0, start), ...bytes.subarray(end, end + last)])
    return [...new Uint8Array(await crypto.subtle.digest('SHA-256', joined))].map((byte) => byte.toString(16).padStart(2, '0')).join('')
  }
  const [old, fresh] = [await digest(signedAs('rsa')), await digest(forged)]
  const patched = swapped(forged, old, fresh)

  expect(patched).not.toEqual(forged)
  expect(await checked(patched)).toBe('changed')
})

test('what comes after the signed part does not count, and broken bytes are never called the same', async () => {
  const more = Uint8Array.from([...SIGNED, ...new TextEncoder().encode('9 0 obj << >> endobj')])
  expect(signaturesOf(more, false)[0]?.kind).toBe('later')
  expect(await checked(more)).toBe('same')

  const file = signedAs('p256 bare')
  const from = new TextDecoder('latin1').decode(file).indexOf('/Contents <') + 11
  for (let at = 0; at < from; at += 7) expect(await checked(file.map((byte, place) => (place === at ? byte ^ 1 : byte)))).not.toBe('same')
})
