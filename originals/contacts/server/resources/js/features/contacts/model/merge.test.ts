import { describe, expect, it } from 'vitest'
import type { ContactView } from '@/types/api'
import { blankFields } from './draft'
import { mergeFields } from './merge'

function view(over: Partial<ContactView>): ContactView {
  return { ...blankFields(), id: 'b/u', uid: 'u', addressBookId: 'b', etag: 'e', hasPhoto: false, updated: '', ...over }
}

describe('mergeFields', () => {
  it('keeps the first value of single fields and unions the lists without duplicates', () => {
    const merged = mergeFields([
      view({ givenName: 'Ada', familyName: 'King', fullName: 'Ada King', emails: [{ label: 'work', value: 'a@x.de' }], labels: ['A'] }),
      view({ givenName: 'Ada', familyName: 'Lovelace', organization: 'Acme', emails: [{ label: 'home', value: 'A@X.de' }, { label: 'home', value: 'b@x.de' }], labels: ['A', 'B'], notes: 'hi' }),
    ])
    expect(merged.familyName).toBe('King')
    expect(merged.organization).toBe('Acme')
    expect(merged.emails.map((entry) => entry.value)).toEqual(['a@x.de', 'b@x.de'])
    expect(merged.labels).toEqual(['A', 'B'])
    expect(merged.notes).toBe('hi')
  })

  it('refuses an empty selection', () => {
    expect(() => mergeFields([])).toThrow()
  })
})
