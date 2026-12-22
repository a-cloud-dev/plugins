import type { Address, ContactFields, ContactView } from '@/types/api'
import { blankFields, composeName, fieldsOfView, type ValueList } from './draft'

export type EditorState = {
  base: ContactFields
  fields: ContactFields
  etag: string
  photo: string | null | undefined
  conflict: readonly (keyof ContactFields)[] | null
}

export type EditorAction =
  | { type: 'field'; key: 'prefix' | 'givenName' | 'middleName' | 'familyName' | 'suffix' | 'nickname' | 'organization' | 'jobTitle' | 'notes' | 'birthday'; value: string | null }
  | { type: 'row'; list: ValueList; index: number; value: string; label: string }
  | { type: 'addRow'; list: ValueList; label: string }
  | { type: 'removeRow'; list: ValueList; index: number }
  | { type: 'address'; index: number; patch: Partial<Address> }
  | { type: 'addAddress'; label: string }
  | { type: 'removeAddress'; index: number }
  | { type: 'labels'; labels: string[] }
  | { type: 'favorite'; value: boolean }
  | { type: 'photo'; photo: string | null }
  | { type: 'conflict'; etag: string; changed: readonly (keyof ContactFields)[] }
  | { type: 'rebase'; view: ContactView }

export function initialEditor(view: ContactView | null, seed?: Partial<ContactFields>): EditorState {
  const fields = view ? fieldsOfView(view) : { ...blankFields(), ...seed }
  return { base: fields, fields, etag: view?.etag ?? '', photo: undefined, conflict: null }
}

function withName(fields: ContactFields): ContactFields {
  return { ...fields, fullName: composeName(fields) || fields.fullName }
}

function replaceAt<T>(list: readonly T[], index: number, value: T): T[] {
  return list.map((entry, at) => (at === index ? value : entry))
}

export function editorReducer(state: EditorState, action: EditorAction): EditorState {
  const { fields } = state
  const next = (change: Partial<ContactFields>): EditorState => ({ ...state, fields: withName({ ...fields, ...change }) })
  switch (action.type) {
    case 'field':
      return next({ [action.key]: action.value })
    case 'row':
      return next({ [action.list]: replaceAt(fields[action.list], action.index, { label: action.label, value: action.value }) })
    case 'addRow':
      return next({ [action.list]: [...fields[action.list], { label: action.label, value: '' }] })
    case 'removeRow':
      return next({ [action.list]: fields[action.list].filter((_, at) => at !== action.index) })
    case 'address': {
      const current = fields.addresses[action.index]
      return current ? next({ addresses: replaceAt(fields.addresses, action.index, { ...current, ...action.patch }) }) : state
    }
    case 'addAddress':
      return next({ addresses: [...fields.addresses, { label: action.label, street: '', locality: '', region: '', postalCode: '', country: '' }] })
    case 'removeAddress':
      return next({ addresses: fields.addresses.filter((_, at) => at !== action.index) })
    case 'labels':
      return next({ labels: action.labels })
    case 'favorite':
      return next({ isFavorite: action.value })
    case 'photo':
      return { ...state, photo: action.photo }
    case 'conflict':
      return { ...state, etag: action.etag, conflict: action.changed }
    case 'rebase':
      return { ...state, base: fieldsOfView(action.view), etag: action.view.etag, conflict: null }
  }
}
