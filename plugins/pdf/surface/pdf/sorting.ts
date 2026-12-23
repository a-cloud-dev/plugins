import type { Words } from '../core/words.ts'
import type { Comment } from './model.ts'

export type Order = 'page' | 'date' | 'author' | 'kind'

export const ORDERS: readonly { order: Order; words: Words }[] = [
  { order: 'page', words: ['By page', 'Nach Seite'] },
  { order: 'date', words: ['Newest first', 'Neueste zuerst'] },
  { order: 'author', words: ['By person', 'Nach Person'] },
  { order: 'kind', words: ['By kind', 'Nach Art'] },
]

export function timeOf(pdf: string | null): number | null {
  const found = /^D:(\d{4})(\d\d)?(\d\d)?(\d\d)?(\d\d)?(\d\d)?(?:([+-])(\d\d)'?(\d\d)?|Z)?/.exec(pdf ?? '')
  if (!found) return null
  const [, year, month = '01', day = '01', hour = '00', minute = '00', second = '00', way, ahead = '00', more = '00'] = found
  const at = Date.parse(`${year}-${month}-${day}T${hour}:${minute}:${second}${way ? `${way}${ahead}:${more}` : 'Z'}`)
  return Number.isNaN(at) ? null : at
}

const onPage = (a: Comment, b: Comment): number => a.page - b.page || a.box[1] - b.box[1]

const WAYS: Record<Order, (a: Comment, b: Comment) => number> = {
  page: onPage,
  date: (a, b) => (timeOf(b.changed) ?? 0) - (timeOf(a.changed) ?? 0) || onPage(a, b),
  author: (a, b) => (a.author ?? '').localeCompare(b.author ?? '') || onPage(a, b),
  kind: (a, b) => a.kind.localeCompare(b.kind) || onPage(a, b),
}

export const inOrder = (order: Order) => WAYS[order]
