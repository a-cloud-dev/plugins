import { CloudOffIcon, EyeIcon, LoaderIcon, RadioIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { Callout } from '@/ui/Callout'
import { Dialog } from '@/ui/Dialog'
import { Icon } from '@/ui/Icon'

export type CollabStatusKind = 'connecting' | 'live' | 'offline' | 'view' | 'revoked' | 'reset'

export type CollabLabels = {
  live: string
  connecting: string
  offline: string
  view: string
  retry: string
  viewBanner: string
  viewCopy: string
  revokedTitle: string
  revokedBody: string
  revokedBack: string
  resetTitle: string
  resetBody: string
  resetKeep: string
  resetReload: string
  resetCopy: string
}

const chip = 'inline-flex h-8 items-center gap-1 text-sm text-muted-foreground'

type StatusProps = {
  status: CollabStatusKind
  pending: number
  labels: CollabLabels
  onRetry: () => void
}

export function CollabStatusChip({ status, pending, labels, onRetry }: StatusProps) {
  if (status === 'live')
    return (
      <span className={chip}>
        <Icon icon={RadioIcon} size={14} />
        {labels.live}
      </span>
    )
  if (status === 'connecting')
    return (
      <span className={chip}>
        <Icon icon={LoaderIcon} size={14} />
        {labels.connecting}
      </span>
    )
  if (status === 'view')
    return (
      <span className={chip}>
        <Icon icon={EyeIcon} size={14} />
        {labels.view}
      </span>
    )
  if (status !== 'offline') return null
  return (
    <span role="status" className={`${chip} gap-2`}>
      <Icon icon={CloudOffIcon} size={14} />
      {labels.offline}
      {pending > 0 ? <span className="rounded-sm bg-muted px-1 text-xs">{pending}</span> : null}
      <Button variant="text" compact onClick={onRetry}>
        {labels.retry}
      </Button>
    </span>
  )
}

export function ViewOnlyBanner({ labels, onCopy, busy }: { labels: CollabLabels; onCopy: () => void; busy: boolean }) {
  return (
    <Callout tone="warning">
      <span>{labels.viewBanner}</span>{' '}
      <Button variant="text" compact onClick={onCopy} disabled={busy}>
        {labels.viewCopy}
      </Button>
    </Callout>
  )
}

export function RevokedState({ labels, onBack }: { labels: CollabLabels; onBack: () => void }) {
  return (
    <div role="alert" className="grid justify-items-center gap-3 p-8 text-center">
      <p className="text-lg font-semibold">{labels.revokedTitle}</p>
      <p className="max-w-md text-sm text-muted-foreground">{labels.revokedBody}</p>
      <Button variant="filled" onClick={onBack}>
        {labels.revokedBack}
      </Button>
    </div>
  )
}

type ResetProps = {
  open: boolean
  hasChanges: boolean
  busy: boolean
  labels: CollabLabels
  onCopy: () => void
  onReload: () => void
  onKeep: () => void
}

export function ResetDialog({ open, hasChanges, busy, labels, onCopy, onReload, onKeep }: ResetProps) {
  if (!open) return null
  return (
    <Dialog
      open
      onOpenChange={(next) => (next ? undefined : onKeep())}
      title={labels.resetTitle}
      description={labels.resetBody}
      width={480}
      actions={
        <>
          <Button variant="text" onClick={onKeep}>
            {labels.resetKeep}
          </Button>
          <Button variant={hasChanges ? 'text' : 'filled'} onClick={onReload} disabled={busy}>
            {labels.resetReload}
          </Button>
          {hasChanges ? (
            <Button variant="filled" onClick={onCopy} disabled={busy}>
              {labels.resetCopy}
            </Button>
          ) : null}
        </>
      }
    />
  )
}
