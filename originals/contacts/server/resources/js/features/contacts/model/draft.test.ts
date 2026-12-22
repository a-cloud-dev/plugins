import { describe, expect, it } from 'vitest'
import type { ContactView } from '@/types/api'
import { blankFields, cleanFields, composeName, displayName, fieldsOfView, hasChanges, isBlank, patchOf } from './draft'

function view(over: Partial<ContactView> = {}): ContactView {
  return { ...blankFields(), id: 'b/u', uid: 'u', addressBookId: 'b', etag: 'e', hasPhoto: false, updated: '', ...over }
}

describe('draft', () => {
  it('composes names from the structured parts', () => {
    expect(composeName({ prefix: 'Dr.', givenName: 'Ada', middleName: '', familyName: 'Lovelace', suffix: 'MBE' })).toBe('Dr. Ada Lovelace MBE')
  })

  it('splits a bare full name into first and last name for editing', () => {
    const fields = fieldsOfView(view({ fullName: 'Mary Ann Smith' }))
    expect(fields.givenName).toBe('Mary Ann')
    expect(fields.familyName).toBe('Smith')
  })

  it('does not report the split as a change', () => {
    const base = fieldsOfView(view({ fullName: 'Mary Smith' }))
    expect(hasChanges(base, { ...base })).toBe(false)
    expect(patchOf(base, base)).toEqual({})
  })

  it('sends only the changed fields and recomputes the full name', () => {
    const base = fieldsOfView(view({ givenName: 'Ada', familyName: 'King', fullName: 'Ada King' }))
    const patch = patchOf(base, { ...base, familyName: 'Lovelace', phones: [{ label: 'mobile', value: ' 123 ' }, { label: 'home', value: '  ' }] })
    expect(patch).toEqual({ familyName: 'Lovelace', fullName: 'Ada Lovelace', phones: [{ label: 'mobile', value: '123' }] })
  })

  it('sends the photo only when asked to', () => {
    const base = blankFields()
    expect(patchOf(base, base, null)).toEqual({ photo: null })
    expect(patchOf(base, base, 'data:image/png;base64,AA==')).toEqual({ photo: 'data:image/png;base64,AA==' })
  })

  it('drops empty rows and empty addresses', () => {
    const cleaned = cleanFields({ ...blankFields(), emails: [{ label: 'work', value: '' }], addresses: [{ label: 'home', street: ' ', locality: '', region: '', postalCode: '', country: '' }] })
    expect(cleaned.emails).toEqual([])
    expect(cleaned.addresses).toEqual([])
  })

  it('names a contact without a name by its company, email or phone', () => {
    expect(displayName({ ...blankFields(), organization: 'Acme' })).toBe('Acme')
    expect(displayName({ ...blankFields(), emails: [{ label: 'work', value: 'a@b.de' }] })).toBe('a@b.de')
    expect(isBlank(blankFields())).toBe(true)
    expect(isBlank({ ...blankFields(), notes: 'x' })).toBe(false)
  })
})
