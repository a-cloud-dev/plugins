import type { SurfaceEntry } from '@a-cloud/ui/surface'
import { shelvesOf } from '../../page/shared/more.ts'
import type { Rail, RailRow } from '../../page/shared/rail.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import type { MessageView } from './link.ts'
import { readableOf } from './markup.ts'

type Say = (key: string) => string
export type Choice = Extract<SurfaceEntry, { label: string }>
export type May = { canSend: boolean; canBegin: boolean; canManage: boolean; inChannel: boolean; inThread: boolean; isSealed?: boolean }

export const withoutKeys = (entries: readonly Choice[]): Choice[] => entries.map(({ keys: _, ...entry }) => entry)

export const MESSAGE_KEYS: Record<string, string> = { r: 'react', t: 'thread', q: 'quote', f: 'forward', x: 'choose', a: 'save', m: 'remind', u: 'unread', p: 'pin', l: 'link', c: 'copy', e: 'edit', Delete: 'delete', Backspace: 'delete' }

export const isSilent = ({ kind }: MessageView): boolean => kind === 'deleted' || kind === 'encrypted'

export const linkOf = ({ room, id, thread }: MessageView): string => pathOf(room, { at: thread ?? id, thread })

export function carrying(entries: readonly Choice[], message: MessageView): Choice[] {
  return entries.map((entry) => (entry.id === 'link' ? { ...entry, copy: linkOf(message) } : entry.id === 'copy' ? { ...entry, copy: { text: readableOf(message.text) } } : entry))
}

const NOT_SEALED = new Set(['forward', 'choose', 'save', 'remind', 'pin'])

export const messageEntries = (message: MessageView, may: May, t: Say): Choice[] => {
  const all = entriesOf(message, may, t)
  return may.isSealed ? all.filter((entry) => !NOT_SEALED.has(entry.id)) : all
}

function entriesOf(message: MessageView, may: May, t: Say): Choice[] {
  if (isSilent(message)) return []
  const isOwnText = message.mine && message.file === null && message.poll === null
  const canDelete = message.mine || may.canManage
  const answers: Choice[] = [
    ...(may.canSend ? [{ id: 'react', label: t('react.more'), icon: 'smile', keys: 'r' } as const] : []),
    ...(may.canSend && may.inChannel && !may.inThread ? [{ id: 'thread', label: t('thread.answer'), icon: 'comment', keys: 't' } as const] : []),
    ...(may.canBegin ? [{ id: 'quote', label: t('quote.answer'), icon: 'reply', keys: 'q' } as const] : []),
  ]
  return [
    ...answers,
    { id: 'forward', label: t('forward'), icon: 'forward', keys: 'f' },
    ...(message.file !== null && message.file.node === null && message.sealed === null ? [{ id: 'keep', label: t('keep.do'), icon: 'download' } as const] : []),
    { id: 'choose', label: t('choose.do'), icon: 'select', keys: 'x' },
    { id: 'save', label: t(message.saved ? 'save.undo' : 'save.do'), icon: 'bookmark', keys: 'a', separator: true },
    { id: 'remind', label: t('remind.do'), icon: 'clock', keys: 'm' },
    { id: 'unread', label: t('unread.do'), icon: 'inbox', keys: 'u' },
    ...(may.canBegin ? [{ id: 'pin', label: t(message.pinned ? 'pin.undo' : 'pin.do'), icon: 'pin', keys: 'p', separator: true } as const] : []),
    { id: 'link', label: t('message.link'), icon: 'link', keys: 'l', separator: !may.canBegin },
    ...(message.text.trim() === '' ? [] : [{ id: 'copy', label: t('message.copy'), icon: 'copy', keys: 'c' } as const]),
    ...(isOwnText && may.canSend ? [{ id: 'edit', label: t('message.edit'), icon: 'edit', keys: 'e', separator: true } as const] : []),
    ...(canDelete ? [{ id: 'delete', label: t('message.delete'), icon: 'trash', keys: 'delete', danger: true, separator: !(isOwnText && may.canSend) } as const] : []),
  ]
}

export function rowEntries(row: RailRow, area: Rail['area'], shelves: Rail['shelves'], t: Say): Choice[] {
  const isChat = area === 'chat'
  const moves = isChat ? shelvesOf({ shelf: row.shelf, shelves, isChannel: false }, t) : []
  return [
    { id: 'pin', label: t(row.starred ? 'star.undo' : 'star.do'), icon: 'pin' },
    { id: 'read', label: t(row.unread > 0 ? 'unreads.read' : 'unread.do'), icon: row.unread > 0 ? 'check' : 'inbox' },
    ...(row.invited ? [] : [{ id: 'mute', label: t(row.muted ? 'mute.undo' : 'mute.do'), icon: row.muted ? 'bell' : 'muted' } as const]),
    ...moves,
    ...(isChat ? [{ id: 'fresh', label: t('shelf.intoNew'), icon: 'plus', separator: moves.length === 0 } as const] : []),
    ...(row.invited ? [] : [{ id: 'hide', label: t(row.hidden ? 'channel.show' : 'chat.hide'), icon: row.hidden ? 'eye' : 'archive', separator: true } as const]),
  ]
}

export const NORMAL = 'normal'
const LEVELS = [NORMAL, 'important', 'urgent']

type Written = { isSealed?: boolean; isNarrow?: boolean; asks: boolean; asPost: boolean; isLarge: boolean; level: string }

export function writingEntries({ asks, asPost, isLarge, level, isSealed = false, isNarrow = false }: Written, t: Say): Choice[] {
  const levels = asPost ? [...LEVELS, 'announcement'] : LEVELS
  return [
    ...(isNarrow && !isSealed ? [{ id: 'files', label: t('write.fromFiles'), icon: 'folder' } as const] : []),
    ...(asks ? [{ id: 'poll', label: t('poll.new'), icon: 'chart' } as const] : []),
    ...(asPost ? [] : [{ id: 'large', label: t('write.large'), checked: isLarge, keys: 'mod+shift+x' }]),
    ...(isSealed ? [] : levels).map((id) => ({ id, label: id === NORMAL ? t('level.normal') : t(`level.${id}`), checked: (level || NORMAL) === id, separator: id === NORMAL && (asks || !asPost) })),
  ]
}
