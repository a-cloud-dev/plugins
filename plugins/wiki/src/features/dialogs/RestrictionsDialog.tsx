import { useState } from 'react'
import { useT } from '@/i18n'
import { TagChip } from '@/ui/kit'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { Skeleton } from '@/ui/Skeleton'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import type { WikiRestriction } from '@/types/api'
import { send, wikiApi } from '../data/api'
import { PeoplePicker, type Grantee } from './PeoplePicker'

type Props = { pageId: number; onClose: () => void }

const same = (left: Grantee, right: Grantee) => left.userId === right.userId && left.groupId === right.groupId

function split(rows: readonly WikiRestriction[], kind: string): Grantee[] {
  return rows.filter((row) => row.kind === kind).map((row) => ({ userId: row.userId, groupId: row.groupId, name: row.name }))
}

export function RestrictionsDialog({ pageId, onClose }: Props) {
  const t = useT()
  const loaded = useAsyncResult<WikiRestriction[] | 'failed' | null>('load', () => wikiApi.restrictions(pageId).catch(() => 'failed' as const), null, 0)
  const rows = loaded === 'failed' ? null : loaded
  const [view, setView] = useState<Grantee[] | null>(null)
  const [edit, setEdit] = useState<Grantee[] | null>(null)
  const viewers = view ?? (rows ? split(rows, 'view') : null)
  const editors = edit ?? (rows ? split(rows, 'edit') : null)
  const ref = (grantee: Grantee) => ({ userId: grantee.userId, groupId: grantee.groupId })
  const save = () => send('put', `/wiki/pages/${pageId}/restrictions`, { view: (viewers ?? []).map(ref), edit: (editors ?? []).map(ref) }, { onSuccess: onClose })
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('wiki.restrict.title')}
      description={t('wiki.restrict.body')}
      width={560}
      closeLabel={t('wiki.close')}
      actions={
        <>
          <Button variant="text" onClick={onClose}>
            {t('wiki.cancel')}
          </Button>
          <Button variant="filled" disabled={viewers === null} onClick={save}>
            {t('wiki.save')}
          </Button>
        </>
      }
    >
      {loaded === 'failed' ? (
        <p role="alert" className="text-sm text-destructive">
          {t('wiki.load.failed')}
        </p>
      ) : viewers === null || editors === null ? (
        <Skeleton rows={4} />
      ) : (
        <div className="grid gap-6 pt-1">
          <Section title={t('wiki.restrict.view')} hint={t('wiki.restrict.viewHint')} empty={t('wiki.restrict.everyone')} list={viewers} onChange={setView} />
          <Section title={t('wiki.restrict.edit')} hint={t('wiki.restrict.editHint')} empty={t('wiki.restrict.everyoneEdit')} list={editors} onChange={setEdit} />
        </div>
      )}
    </Dialog>
  )
}

function Section({ title, hint, empty, list, onChange }: { title: string; hint: string; empty: string; list: Grantee[]; onChange: (next: Grantee[]) => void }) {
  return (
    <section className="grid gap-2">
      <h3 className="text-sm font-medium">{title}</h3>
      <p className="text-xs text-muted-foreground">{hint}</p>
      <div className="flex flex-wrap gap-1.5">
        {list.length === 0 ? <p className="text-sm text-muted-foreground">{empty}</p> : null}
        {list.map((entry) => (
          <TagChip key={`${entry.userId}-${entry.groupId}`} label={entry.name} onDelete={() => onChange(list.filter((other) => !same(other, entry)))} />
        ))}
      </div>
      <PeoplePicker exclude={(row) => list.some((entry) => same(entry, row))} onPick={(row) => onChange([...list, row])} />
    </section>
  )
}
