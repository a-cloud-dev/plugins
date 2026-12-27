import type { NoticeLine } from '../generated.ts'
import { pathOf } from './rooms.ts'

export const wayOf = (notice: NoticeLine): string => pathOf(notice.room, { ...(notice.kind === 'call' ? {} : { at: notice.root ?? notice.event, thread: notice.root }), list: 'activity' })

export const chosen = (notices: NoticeLine[], kind: string, onlyUnread: boolean): NoticeLine[] => notices.filter((notice) => (kind === '' || notice.kind === kind) && (!onlyUnread || !notice.seen))

export function namesOf(names: string[], and: string, more: string): string {
  const [last, ...before] = names.slice(0, 3).reverse()
  if (names.length > 3) return `${names.slice(0, 2).join(', ')} ${more}`
  return before.length === 0 ? (last ?? '') : `${before.reverse().join(', ')} ${and} ${last}`
}
