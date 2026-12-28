import { expect, test } from 'vitest'
import { leftOver } from './leftOver.ts'
import type { Attachment } from './types.ts'

const file = (id: number, blob: string): Attachment => ({ id, blob, name: `${blob}.png`, media_type: 'image/png', size: 1, picture: true, person: { id: '1', name: 'Ada' }, created_at: '2026-01-01T00:00:00Z', older: [] })

test('a picture that stands in the text or on top of the page is not listed below it', () => {
  const all = [file(1, 'quay'), file(2, 'crane'), file(3, 'cover'), file(4, 'quay2')]
  const doc = { type: 'doc', content: [{ type: 'panel', content: [{ type: 'image', attrs: { src: 'upload:quay' } }] }] }
  expect(leftOver(all, doc, 'attachment:3').map((one) => one.id)).toEqual([2, 4])
  expect(leftOver(all, null, '')).toEqual(all)
})
