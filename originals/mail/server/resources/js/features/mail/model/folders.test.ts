import { describe, expect, test } from 'vitest'
import type { MailboxView } from '@/types/api'
import { depthOf, destinationOf, hasChildren, joinName, leafOf, parentOf } from './folders'

const box = (name: string, role: string | null = null): MailboxView => ({ id: 1, name, role, total: 0, unseen: 0 })

describe('folders', () => {
  test('nesting is read from the slashes of the name', () => {
    const nested = box('Work/Clients/Acme')
    expect(depthOf(nested)).toBe(2)
    expect(leafOf(nested)).toBe('Acme')
    expect(parentOf(nested)).toBe('Work/Clients')
    expect(joinName('Work', ' New / part ')).toBe('Work/New   part')
    expect(joinName('', 'Top')).toBe('Top')
  })

  test('only the system mailboxes that take mail and the custom folders accept a drop', () => {
    expect(destinationOf(box('Inbox', 'inbox'))).toBe('inbox')
    expect(destinationOf(box('Trash', 'trash'))).toBe('trash')
    expect(destinationOf(box('Sent', 'sent'))).toBeNull()
    expect(destinationOf(box('Drafts', 'drafts'))).toBeNull()
    expect(destinationOf(box('Work'))).toBe('folder')
  })

  test('a folder knows whether it has children', () => {
    expect(hasChildren(box('Work'), [box('Work'), box('Work/A'), box('Workshop')])).toBe(true)
    expect(hasChildren(box('Work'), [box('Work'), box('Workshop')])).toBe(false)
  })
})
