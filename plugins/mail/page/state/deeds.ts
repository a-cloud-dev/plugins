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
  if (act === 'label') return value.split(' ').some((one) => `label:${one}` === place.replace(':', ':-'))
  if (act === 'unstar') return place === 'starred'
  if (!LEAVING.includes(act)) return false
  if (act === 'move') return place !== `folder:${value}`
  if (act === 'archive' || act === 'mute') return isInbox(place) || place.startsWith('folder:')
  if (act === 'snooze') return isInbox(place)
  return true
}

const relabelled = (held: string[], changes: string[]): string[] => [...held.filter((label) => !changes.some((one) => one.slice(1) === label)), ...changes.filter((one) => one.startsWith('+')).map((one) => one.slice(1))]

export function changeOf(act: Act, row: Row, place: string, value: string): Change {
  if (leaves(act, place, value)) return { gone: true }
  if (act === 'read' || act === 'unread') return { unread: act === 'unread' }
  if (act === 'star' || act === 'unstar') return { starred: act === 'star' }
  if (act === 'label') return { labels: relabelled(row.labels, value.split(' ')) }
  return {}
}

export const QUIET: Act[] = ['star', 'unstar', 'read', 'unread']

function saidOf(act: Act, value: string, place: string): string {
  if (act === 'trash' && place === 'drafts') return 'discard'
  if (act !== 'label') return act
  if (value.includes(' ')) return 'labels'
  return value.startsWith('-') ? 'unlabel' : 'label'
}

export const didWords = (t: Texts, { act, value = '', name = '' }: { act: Act; value?: string; name?: string }, place: string, amount: number): string => many(t, `did.${saidOf(act, value, place)}`, amount).replace('{name}', () => name)

export function actsFor(place: string): Act[] {
  if (place === 'trash') return ['inbox', 'delete', 'read']
  if (place === 'spam') return ['inbox', 'delete', 'read']
  if (place === 'snoozed') return ['unsnooze', 'archive', 'trash', 'read']
  if (place === 'scheduled') return []
  if (place === 'drafts') return ['trash']
  return ['archive', 'trash', 'read', 'snooze']
}
