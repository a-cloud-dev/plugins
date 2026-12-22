import { router } from '@inertiajs/react'
import type { MailKey, MailTranslator } from '../messages'
import { withQuery } from '@/http/url'
import type { MailListView, MailRowView, MailboxView } from '@/types/api'

export const PAGE_SIZE = 50

export type Place = { folder: number | null; query: string; offset: number; label?: string }

export function placeOf(list: MailListView): Place {
  return { folder: list.folder, query: list.query, offset: list.offset, label: list.label ?? undefined }
}

export function mailUrl(place: Place, thread: number | null = null): string {
  const base = place.folder === null ? '/mail/search' : `/mail/folders/${place.folder}`
  return withQuery(base, { label: place.label, q: place.query || undefined, offset: place.offset || undefined, thread: thread ?? undefined })
}

const BASE_PROPS = ['mailboxes', 'list', 'thread', 'badges'] as const

export function go(url: string): void {
  router.get(url, {}, { preserveState: true, preserveScroll: true, only: [...BASE_PROPS] })
}

export function flush(): void {
  router.flushAll()
}

export function reload(extra: readonly string[] = []): void {
  flush()
  router.reload({ only: [...BASE_PROPS, ...extra] })
}

export function neighbour(rows: MailRowView[], thread: number | null, step: number): MailRowView | null {
  if (rows.length === 0) return null
  const at = rows.findIndex((row) => row.threadId === thread)
  if (at === -1) return rows[step > 0 ? 0 : rows.length - 1] ?? null
  return rows[at + step] ?? null
}

export const ROLE_KEYS: Record<string, MailKey> = {
  inbox: 'mail.role.inbox',
  drafts: 'mail.role.drafts',
  sent: 'mail.role.sent',
  archive: 'mail.role.archive',
  junk: 'mail.role.junk',
  trash: 'mail.role.trash',
}

export function mailboxLabel(mailbox: MailboxView, t: MailTranslator): string {
  const key = ROLE_KEYS[mailbox.role ?? '']
  return key ? t(key) : (mailbox.name.split('/').pop() ?? mailbox.name)
}
