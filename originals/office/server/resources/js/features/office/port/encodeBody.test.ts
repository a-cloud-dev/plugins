import { gunzipSync } from 'node:zlib'
import { describe, expect, test } from 'vitest'
import { COMPRESS_FROM_BYTES, encodeBody } from './encodeBody'

describe('encodeBody', () => {
  test('a small body stays plain JSON without a content encoding', async () => {
    const encoded = await encodeBody({ revision: 'r1', model: { kind: 'document' } })
    expect(typeof encoded.data).toBe('string')
    expect(encoded.headers['Content-Encoding']).toBeUndefined()
  })

  test('a large body is gzipped, smaller than the JSON, and unpacks to the same value', async () => {
    const value = { revision: 'r1', isCheckpoint: false, model: { doc: Array.from({ length: 400 }, (_, index) => ({ type: 'paragraph', text: `line ${index} of the document` })) } }
    const json = JSON.stringify(value)
    expect(json.length).toBeGreaterThan(COMPRESS_FROM_BYTES)
    const encoded = await encodeBody(value)
    expect(encoded.headers['Content-Encoding']).toBe('gzip')
    if (!(encoded.data instanceof Blob)) throw new Error('the body was not compressed')
    const bytes = Buffer.from(await encoded.data.arrayBuffer())
    expect(bytes.length).toBeLessThan(json.length / 2)
    expect(JSON.parse(gunzipSync(bytes).toString('utf8'))).toEqual(value)
  })
})
