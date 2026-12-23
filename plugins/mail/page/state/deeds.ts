import type { Texts } from '../shared/format.ts'
import { many } from '../shared/format.ts'
import type { Act, Kind, Row } from '../shared/types.ts'

export type Change = Partial<Pick<Row, 'unread' | 'starred' | 'labels'>> & { gone?: boolean }

const LEAVING: Act[] = ['archive', 'trash', 'delete', 'spam', 'move', 'mute', 'snooze']

export const isInbox = (place: string): boolean => place === 'inbox' || place.startsWith('category:')

function leaves(act: Act, place: string, value: string): boolean {
  if (act === 'unsnooze') return place === 'snoozed'
  if (act === 'inbox') return ['spam', 'trash', 'snoozed'].includes(place)
  if (act === 'category') return place === 'inbox' ? value !== 'primary' : place.startsWith('category:') && place !== `category:${value}`
  if (act === 'unlabel') return place === `label:${value}`
  if (act === 'unstar') return place === 'starred'
  if (!LEAVING.includes(act)) return false
  if (act === 'move') return place !== `folder:${value}`
  if (act === 'archive' || act === 'mute') return isInbox(place) || place.startsWith('folder:')
  if (act === 'snooze') return isInbox(place)
  return true
}

export function changeOf(act: Act, row: Row, place: string, value: string): Change {
  if (leaves(act, place, value)) return { gone: true }
  if (act === 'read' || act === 'unread') return { unread: act === 'unread' }
  if (act === 'star' || act === 'unstar') return { starred: act === 'star' }
  if (act === 'label') return { labels: [...new Set([...row.labels, value])] }
  if (act === 'unlabel') return { labels: row.labels.filter((label) => label !== value) }
  return {}
}

export const QUIET: Act[] = ['star', 'unstar', 'read', 'unread']

export const didWords = (t: Texts, act: Act, amount: number, name: string): string => many(t, `did.${act}`, amount).replace('{name}', () => name)

export function actsFor(place: string): Act[] {
  if (place === 'trash') return ['inbox', 'delete', 'read']
  if (place === 'spam') return ['inbox', 'delete', 'read']
  if (place === 'snoozed') return ['unsnooze', 'archive', 'trash', 'read']
  if (['scheduled', 'drafts'].includes(place)) return []
  return ['archive', 'trash', 'read', 'snooze']
}

export const awayKind = (kind: Kind | null): string => (kind === 'spam' || kind === 'trash' ? kind : '')
