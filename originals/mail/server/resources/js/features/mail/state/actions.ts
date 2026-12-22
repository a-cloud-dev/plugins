import type { MailDestination, MailListView, MailMessageView, MailRowView, MailboxView } from '@/types/api'
import { HttpFailure } from '@/http/client'
import { notifyError } from '@/ui/hooks/snackbar'
import { mailApi } from '../data/mailApi'
import { flush, go, mailUrl, neighbour, placeOf, reload } from '../model/nav'
import { useMailT } from '../messages'

export type Target = { mailboxId: number; uids: number[]; threadId: number | null }

export function rowTarget(row: MailRowView, folder: number | null): Target {
  return { mailboxId: row.message.mailboxId, uids: [row.message.uid], threadId: folder === null || row.count <= 1 ? null : row.threadId }
}

export function threadTargets(messages: MailMessageView[], folder: number | null): Target[] {
  const groups = new Map<number, number[]>()
  for (const message of messages) {
    if (folder !== null && message.message.mailboxId !== folder) continue
    groups.set(message.message.mailboxId, [...(groups.get(message.message.mailboxId) ?? []), message.message.uid])
  }
  return [...groups].map(([mailboxId, uids]) => ({ mailboxId, uids, threadId: null }))
}

export type MailActions = ReturnType<typeof useMailActions>

export function useMailActions(mailboxes: MailboxView[], list: MailListView, openThread: number | null) {
  const t = useMailT()
  const place = placeOf(list)
  const role = mailboxes.find((mailbox) => mailbox.id === list.folder)?.role ?? null

  const run = async (work: Promise<unknown>): Promise<boolean> => {
    try {
      await work
      return true
    } catch (cause) {
      notifyError(cause instanceof HttpFailure ? cause.message : t('mail.error.network'))
      return false
    }
  }

  const leave = (row: MailRowView | null) => {
    flush()
    const next = row ? (neighbour(list.rows, row.threadId, 1) ?? neighbour(list.rows, row.threadId, -1)) : null
    go(mailUrl(place, next && next.threadId !== row?.threadId ? next.threadId : null))
  }

  const move = async (targets: Target[], to: MailDestination, row: MailRowView | null = null) => {
    const done = await run(Promise.all(targets.map((target) => mailApi.move({ ...target, to, targetId: null }))))
    if (done) leave(row ?? list.rows.find((candidate) => candidate.threadId === openThread) ?? null)
  }

  const flag = async (targets: Target[], flag: 'seen' | 'flagged', value: boolean) => {
    const done = await run(Promise.all(targets.map((target) => mailApi.flag({ ...target, flag, value }))))
    if (done) reload()
  }

  const label = async (targets: Target[], name: string, value: boolean) => {
    const done = await run(Promise.all(targets.map((target) => mailApi.label({ ...target, label: name, value }))))
    if (done) reload(['labels'])
  }

  const open = async (row: MailRowView) => {
    if (row.unseen > 0 && !row.draft) await run(mailApi.flag({ ...rowTarget(row, list.folder), flag: 'seen', value: true }))
    go(mailUrl(place, row.threadId))
  }

  const archiveTo: MailDestination = role === 'archive' ? 'inbox' : 'archive'
  const removal: MailDestination = role === 'trash' || role === 'drafts' ? 'delete' : 'trash'
  return { run, move, flag, label, open, leave, archiveTo, removal, role }
}
