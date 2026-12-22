import { describe, expect, it } from 'vitest'
import type { ContactView } from '@/types/api'
import { blankFields, hasChanges, patchOf } from './draft'
import { editorReducer, initialEditor } from './editorState'

const VIEW: ContactView = { ...blankFields(), id: 'b/u', uid: 'u', addressBookId: 'b', etag: 'e1', hasPhoto: false, updated: '', givenName: 'Ada', familyName: 'King', fullName: 'Ada King', phones: [{ label: 'mobile', value: '1' }] }

describe('editor reducer', () => {
  it('keeps the full name in step with the name parts', () => {
    const state = editorReducer(initialEditor(VIEW), { type: 'field', key: 'familyName', value: 'Lovelace' })
    expect(state.fields.fullName).toBe('Ada Lovelace')
  })

  it('adds, edits and removes rows', () => {
    let state = initialEditor(VIEW)
    state = editorReducer(state, { type: 'addRow', list: 'emails', label: 'home' })
    state = editorReducer(state, { type: 'row', list: 'emails', index: 0, value: 'a@b.de', label: 'work' })
    expect(state.fields.emails).toEqual([{ label: 'work', value: 'a@b.de' }])
    state = editorReducer(state, { type: 'removeRow', list: 'emails', index: 0 })
    expect(state.fields.emails).toEqual([])
    expect(hasChanges(state.base, state.fields)).toBe(false)
  })

  it('never touches the original while editing', () => {
    const state = initialEditor(VIEW)
    editorReducer(state, { type: 'field', key: 'nickname', value: 'x' })
    expect(state.fields.nickname).toBe('')
  })

  it('keeps input after a conflict and rebases the etag only', () => {
    let state = editorReducer(initialEditor(VIEW), { type: 'row', list: 'phones', index: 0, value: '999', label: 'mobile' })
    state = editorReducer(state, { type: 'conflict', etag: 'e2', changed: ['phones'] })
    expect(state.fields.phones[0]?.value).toBe('999')
    expect(state.etag).toBe('e2')
    expect(patchOf(state.base, state.fields)).toEqual({ phones: [{ label: 'mobile', value: '999' }] })
  })

  it('edits addresses and photo', () => {
    let state = editorReducer(initialEditor(null), { type: 'addAddress', label: 'home' })
    state = editorReducer(state, { type: 'address', index: 0, patch: { street: 'Weg 1' } })
    state = editorReducer(state, { type: 'photo', photo: null })
    expect(state.fields.addresses[0]?.street).toBe('Weg 1')
    expect(state.photo).toBeNull()
  })
})
