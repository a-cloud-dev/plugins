import { fieldsOf } from './picture.ts'

export type Shared = { id: number; party: string; name: string; group: boolean; role: string }
type Party = { id: string; title: string; group?: boolean }

const listOf = (data: unknown): unknown[] => (Array.isArray(data) ? data : [])

export const partiesOf = (data: unknown): Party[] =>
  listOf(data).map((one) => {
    const { id, name, group } = fieldsOf(one)
    return { id: String(id), title: String(name), ...(group === true ? { group: true } : {}) }
  })

export const sharesOf = (data: unknown): Shared[] =>
  listOf(data).map((one) => {
    const { id, party, name, group, role } = fieldsOf(one)
    return { id: Number(id), party: String(party), name: String(name), group: group === true, role: String(role) }
  })

export type Folder = { id: number; name: string }

export const foldersOf = (data: unknown): Folder[] =>
  listOf(data).map((one) => {
    const { id, name } = fieldsOf(one)
    return { id: Number(id), name: String(name) }
  })
