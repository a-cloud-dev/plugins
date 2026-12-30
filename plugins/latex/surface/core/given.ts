import { isRecord, text } from './fields.ts'
import { remarksIn, type Remark } from './remarks.ts'
import type { Json } from '@a-cloud/ui/protocol'

export type Entry = { id: string; path: string; kind: string; size: number; blob: string | null; linked: string | null }
export type Role = 'view' | 'comment' | 'edit' | 'owner'
export type Given = { id: string; title: string; main: string; program: string; language: string; role: string; me: string; entries: Entry[]; remarks: Remark[]; isRich: boolean; isPages: boolean; hasDoi: boolean; goal: string; unpack: string }

function entry(value: unknown): Entry[] {
  if (!isRecord(value)) return []
  const { size, blob, linked } = value
  return [{ id: text(value.id), path: text(value.path), kind: text(value.kind), size: typeof size === 'number' ? size : 0, blob: typeof blob === 'string' ? blob : null, linked: typeof linked === 'string' ? linked : null }]
}

export function given(value: Json): Given {
  const held = isRecord(value) ? value : {}
  return {
    id: text(held.id),
    title: text(held.title),
    main: text(held.main),
    program: text(held.program),
    language: text(held.language),
    role: text(held.role),
    me: text(held.me),
    entries: Array.isArray(held.entries) ? held.entries.flatMap(entry) : [],
    remarks: remarksIn(held.remarks),
    isRich: held.isRich === true,
    isPages: held.isPages === true,
    hasDoi: held.hasDoi === true,
    goal: text(held.goal),
    unpack: text(held.unpack),
  }
}

export const mayWrite = ({ role }: Pick<Given, 'role'>): boolean => role === 'edit' || role === 'owner'
export const mayRemark = ({ role }: Pick<Given, 'role'>): boolean => role === 'comment' || mayWrite({ role })
