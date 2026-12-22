import type { ContactChanges, ContactFields, ContactPatch, ContactView } from '@/types/api'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { downloadFile } from '@/http/downloadFile'
import { endProgress, onEscape, showProgress } from '@/ui/hooks/progressToast'
import { percentOf, shouldReport } from '../model/exportProgress'
import { contactsApi } from '../data/contactsApi'
import { isForbidden, isStale } from '../data/errors'
import { refresh, useContacts } from './context'

export type Target = { addressBookId: string; uid: string; etag: string }

const CONCURRENCY = 6

async function inBatches<T, R>(items: readonly T[], run: (item: T) => Promise<R>): Promise<R[]> {
  const results: R[] = []
  for (let at = 0; at < items.length; at += CONCURRENCY) results.push(...(await Promise.all(items.slice(at, at + CONCURRENCY).map(run))))
  return results
}

function groupByBook<T extends { addressBookId: string }>(items: readonly T[]): Map<string, T[]> {
  const groups = new Map<string, T[]>()
  for (const item of items) groups.set(item.addressBookId, [...(groups.get(item.addressBookId) ?? []), item])
  return groups
}

export function useContactActions() {
  const { session, t, books } = useContacts()

  const failure = (cause: unknown) => {
    if (isStale(cause)) notifyError(t('con.stale'))
    else if (isForbidden(cause)) notifyError(t('con.forbidden'))
    else notifyError(t('con.failed'))
    return cause
  }

  const undo = async () => {
    try {
      const entry = await session.undo()
      if (entry) refresh()
      if (entry) notify(t('con.undone', { label: entry.label }))
    } catch (cause) {
      notifyError(isStale(cause) ? t('con.undoStale') : t('con.undoFailed'))
    }
  }

  const redo = async () => {
    try {
      const entry = await session.redo()
      if (entry) refresh()
      if (entry) notify(t('con.redone', { label: entry.label }))
    } catch {
      notifyError(t('con.undoFailed'))
    }
  }

  const done = (label: string, changes: ContactChanges | readonly ContactChanges[], reload = true) => {
    session.commit(label, changes)
    if (reload) refresh()
    notify(label, { action: { label: t('con.undo'), run: () => void undo() } })
  }

  const guard = async <R>(run: () => Promise<R>): Promise<R | null> => {
    try {
      return await run()
    } catch (cause) {
      failure(cause)
      return null
    }
  }

  const create = (book: string, fields: ContactFields, photo?: string) =>
    guard(async () => {
      const changes = await contactsApi.create(book, fields, photo)
      done(t('con.created'), changes, false)
      return changes.changes[0]?.after ?? null
    })

  const update = async (book: string, uid: string, patch: ContactPatch, etag: string): Promise<ContactView | 'stale' | null> => {
    try {
      const changes = await contactsApi.update(book, uid, patch, etag)
      done(t('con.saved'), changes, false)
      return changes.changes[0]?.after ?? null
    } catch (cause) {
      if (isStale(cause)) return 'stale'
      failure(cause)
      return null
    }
  }

  const setFavorite = (target: Target, value: boolean) =>
    guard(async () => {
      const changes = await contactsApi.update(target.addressBookId, target.uid, { isFavorite: value }, target.etag)
      const shared = books.find((entry) => entry.id === target.addressBookId)?.owner
      const text = value ? t('con.favorite.on') : t('con.favorite.off')
      done(shared ? `${text}. ${t('con.share.starHint')}` : text, changes)
      return true
    })

  const remove = (targets: readonly Target[], reload = true) =>
    guard(async () => {
      const changes = await inBatches(targets, (target) => contactsApi.remove(target.addressBookId, target.uid, target.etag))
      done(t.plural('con.deleted', targets.length), changes, reload)
      return true
    })

  const relabel = (targets: readonly Target[], add: readonly string[], drop: readonly string[], label: string) =>
    guard(async () => {
      const changes = await Promise.all(
        [...groupByBook(targets)].map(([book, group]) => contactsApi.relabel(book, { uids: group.map((target) => target.uid), add: [...add], remove: [...drop] })),
      )
      done(label, changes)
      return true
    })

  const renameLabel = (from: string, to: string) =>
    guard(async () => {
      const all = await contactsApi.everyone({ label: from })
      await relabel(all, [to], [from], t('con.labelRenamed', { name: to }))
      return true
    })

  const deleteLabel = (name: string) =>
    guard(async () => {
      const all = await contactsApi.everyone({ label: name })
      if (all.length > 0) await relabel(all, [], [name], t('con.labelDeleted', { name }))
      return true
    })

  const merge = (book: string, keep: string, absorb: readonly string[], fields: ContactFields) =>
    guard(async () => {
      const changes = await contactsApi.merge(book, { keep, absorb: [...absorb], fields })
      done(t('con.merged'), changes)
      return changes.changes.find((change) => change.after)?.after ?? null
    })

  const importText = (book: string, text: string) => guard(() => contactsApi.importText(book, text))

  const finishImport = (created: number, changeIds: readonly string[]) => {
    if (changeIds.length === 0) refresh()
    else done(t.plural('con.imported', created), changeIds.map((changeId) => ({ changeId, changes: [] })))
  }

  const exportContacts = async (book: string, uids?: readonly string[]) => {
    const id = `export:${book}:${uids?.length ?? 'all'}`
    const stop = new AbortController()
    const cancel = { label: t('con.cancel'), run: () => stop.abort() }
    let shown: number | null = null
    showProgress(id, t('con.export.preparing'), null, cancel)
    const release = onEscape(() => stop.abort())
    try {
      await downloadFile(contactsApi.exportUrl(book, uids), 'contacts.vcf', {
        signal: stop.signal,
        onProgress: (received, total) => {
          const next = percentOf(received, total)
          if (!shouldReport(shown, next)) return
          shown = next
          showProgress(id, t('con.export.preparing'), next, cancel)
        },
      })
      endProgress(id)
      notify(t('con.export.ready'))
    } catch (cause) {
      endProgress(id)
      if (stop.signal.aborted) notify(t('con.export.cancelled'))
      else failure(cause)
    } finally {
      release()
    }
  }

  const exportSelection = (targets: readonly Target[]) => {
    const groups = groupByBook(targets)
    for (const [book, group] of groups) void exportContacts(book, group.map((target) => target.uid))
  }

  return { books, undo, redo, create, update, setFavorite, remove, relabel, renameLabel, deleteLabel, merge, importText, finishImport, exportContacts, exportSelection, failure }
}
