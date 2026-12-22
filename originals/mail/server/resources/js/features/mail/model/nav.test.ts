import { describe, expect, test } from 'vitest'
import type { MailRowView } from '@/types/api'
import { mailUrl, neighbour } from './nav'

function row(threadId: number): MailRowView {
  return { message: { mailboxId: 1, uid: threadId }, threadId, subject: '', from: '', preview: '', sentAt: 0, count: 1, unseen: 0, flagged: false, hasAttachment: false, draft: false, labels: [] }
}

describe('navigation', () => {
  test('a folder, a search and an open thread get their own urls', () => {
    expect(mailUrl({ folder: 3, query: '', offset: 0 })).toBe('/mail/folders/3')
    expect(mailUrl({ folder: 3, query: '', offset: 50 }, 9)).toBe('/mail/folders/3?offset=50&thread=9')
    expect(mailUrl({ folder: null, query: 'a b', offset: 0 })).toBe('/mail/search?q=a+b')
  })

  test('j and k step through the rows and stop at the ends', () => {
    const rows = [row(1), row(2), row(3)]
    expect(neighbour(rows, 1, 1)?.threadId).toBe(2)
    expect(neighbour(rows, 3, 1)).toBeNull()
    expect(neighbour(rows, 1, -1)).toBeNull()
    expect(neighbour(rows, null, 1)?.threadId).toBe(1)
    expect(neighbour(rows, null, -1)?.threadId).toBe(3)
    expect(neighbour([], null, 1)).toBeNull()
  })
})
