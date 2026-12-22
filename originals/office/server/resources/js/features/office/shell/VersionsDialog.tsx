import { useState } from 'react'
import { router } from '@inertiajs/react'
import { useFormat, useT, tNow } from '@/i18n'
import { Button } from '@/ui/Button'
import { ConfirmDialog } from '@/ui/ConfirmDialog'
import { Dialog } from '@/ui/Dialog'
import { Skeleton } from '@/ui/Skeleton'
import { versionsCache, loaders } from '@/http/resources'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { useLoad } from '@/ui/hooks/useLoad'
import type { FileVersion } from '@/types/api'

type Props = { fileId: number; canRestore: boolean; onClose: () => void; onRestored: () => void }
function VersionRow({ version, current, canRestore, onRestore }: { version: FileVersion; current: boolean; canRestore: boolean; onRestore: () => void }) {
  const t = useT()
  const format = useFormat()
  return (
    <li className="flex min-h-row items-center justify-between gap-3 border-b border-border last:border-b-0">
      <div className="min-w-0">
        <p className="truncate text-sm">{format.dateTime(version.modifiedAt)}</p>
        <p className="truncate text-xs text-muted-foreground">{current ? t('details.versions.current') : format.bytes(version.size)}</p>
      </div>
      {!current && canRestore ? (
        <Button compact onClick={onRestore}>
          {t('details.versions.restore')}
        </Button>
      ) : null}
    </li>
  )
}

export function VersionsDialog({ fileId, canRestore, onClose, onRestored }: Props) {
  const t = useT()
  const format = useFormat()
  const { state: load, retry } = useLoad(() => {
    versionsCache.invalidate(String(fileId))
    return loaders.versions(fileId)()
  }, String(fileId))
  const [pending, setPending] = useState<FileVersion | null>(null)
  const restore = (version: FileVersion) => {
    setPending(null)
    router.post(
      `/versions/${version.id}/restore`,
      {},
      {
        preserveScroll: true,
        onSuccess: () => {
          versionsCache.invalidate(String(fileId))
          notify(tNow('details.versions.restored'))
          onClose()
          onRestored()
        },
        onError: () => notifyError(tNow('office.versions.restoreFailed')),
      },
    )
  }
  return (
    <>
      <Dialog
        open
        onOpenChange={(open) => (open ? undefined : onClose())}
        title={t('office.versions.title')}
        closeLabel={t('office.common.close')}
        width={420}
        actions={
          <Button variant="text" onClick={onClose}>
            {t('office.common.close')}
          </Button>
        }
      >
        {load.kind === 'loading' ? <Skeleton height={120} /> : null}
        {load.kind === 'error' ? (
          <div role="alert" className="grid justify-items-start gap-2">
            <p className="text-base text-muted-foreground">{t('office.versions.error')}</p>
            <Button compact onClick={retry}>
              {t('office.versions.retry')}
            </Button>
          </div>
        ) : null}
        {load.kind === 'ready' && load.value.length === 0 ? <p className="text-base text-muted-foreground">{t('details.versions.none')}</p> : null}
        {load.kind === 'ready' && load.value.length > 0 ? (
          <ul aria-label={t('office.versions.list')} className="max-h-80 overflow-y-auto">
            {load.value.map((version, index) => (
              <VersionRow key={version.id} version={version} current={index === 0} canRestore={canRestore} onRestore={() => setPending(version)} />
            ))}
          </ul>
        ) : null}
      </Dialog>
      {pending ? (
        <ConfirmDialog
          danger={false}
          title={t('office.versions.restoreTitle')}
          description={t('office.versions.restoreBody', { date: format.dateTime(pending.modifiedAt) })}
          confirmLabel={t('details.versions.restore')}
          cancelLabel={t('office.common.cancel')}
          onConfirm={() => restore(pending)}
          onCancel={() => setPending(null)}
        />
      ) : null}
    </>
  )
}
