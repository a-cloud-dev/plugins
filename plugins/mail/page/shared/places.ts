import type { IconName } from '@a-cloud/ui'
import type { Texts } from './format.ts'
import type { Frame, Kind } from './types.ts'

export type Spot = { place: string; icon: IconName; count?: (frame: Frame) => number; always?: boolean }

const unread = (kind: Kind) => (frame: Frame) => frame.folders.find((folder) => folder.kind === kind)?.unread ?? 0
const total = (kind: Kind) => (frame: Frame) => frame.folders.find((folder) => folder.kind === kind)?.total ?? 0

export const SPOTS: Spot[] = [
  { place: 'inbox', icon: 'inbox', count: unread('inbox') },
  { place: 'starred', icon: 'star' },
  { place: 'snoozed', icon: 'clock', count: (frame) => frame.snoozed },
  { place: 'sent', icon: 'upload' },
  { place: 'drafts', icon: 'edit', count: (frame) => total('drafts')(frame) },
  { place: 'scheduled', icon: 'calendar', count: (frame) => frame.scheduled },
  { place: 'all', icon: 'package' },
  { place: 'spam', icon: 'flag', count: unread('spam') },
  { place: 'trash', icon: 'trash' },
]

export function placeName(t: Texts, frame: Frame, place: string): string {
  const [kind = '', name = ''] = place.split(/:(.*)/s)
  if (kind === 'label') return frame.labels.find((label) => label.keyword === name)?.name ?? name
  if (kind === 'category') return t('place.inbox')
  if (kind === 'folder') return frame.folders.find((folder) => folder.id === name)?.name ?? name
  return t(`place.${kind}`)
}
