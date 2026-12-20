import { HttpFailure } from '@/http/client'
import { useT } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { useDraft } from '../model/draft'

type Props = { first: boolean; onPublish: (summary: string, overwrite: boolean) => Promise<void>; onClose: () => void }

export function PublishDialog({ first, onPublish, onClose }: Props) {
  const t = useT()
  const [{ summary, busy, conflict, failed }, edit] = useDraft({ summary: '', busy: false, conflict: false, failed: false })
  const run = (overwrite: boolean) => {
    edit({ busy: true, failed: false })
    onPublish(summary.trim(), overwrite).catch((cause: unknown) => {
      edit({ busy: false, ...(cause instanceof HttpFailure && cause.status === 412 ? { conflict: true } : { failed: true }) })
    })
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={first ? t('wiki.publish.first') : t('wiki.publish.title')}
      width={480}
      closeLabel={t('wiki.close')}
      actions={
        <>
          <Button variant="text" onClick={onClose}>
            {t('wiki.cancel')}
          </Button>
          {conflict ? (
            <Button variant="danger" disabled={busy} onClick={() => run(true)}>
              {t('wiki.publish.overwrite')}
            </Button>
          ) : (
            <Button variant="filled" disabled={busy} onClick={() => run(false)}>
              {t('wiki.publish')}
            </Button>
          )}
        </>
      }
    >
      <div className="grid gap-4 pt-1">
        {conflict ? (
          <p role="alert" className="text-sm text-destructive">
            {t('wiki.publish.conflict')}
          </p>
        ) : (
          <TextField label={t('wiki.publish.summary')} helper={t('wiki.publish.summary.help')} value={summary} autoFocus onChange={(event) => edit({ summary: event.target.value })} />
        )}
        {failed ? (
          <p role="alert" className="text-sm text-destructive">
            {t('wiki.publish.failed')}
          </p>
        ) : null}
      </div>
    </Dialog>
  )
}
