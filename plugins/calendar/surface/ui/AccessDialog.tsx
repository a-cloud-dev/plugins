import { AccessEntries, AccessEntriesCompact } from './access/AccessEntries'
import { AddAccess, AddAccessCompact } from './access/AddAccess'
import type { AccessDialogProps } from './access/types'
import { Button } from './Button'
import { Dialog } from './Dialog'

export type { AccessDialogProps, AccessEntry, AccessLabels, AccessPicture, AccessRole, AccessTarget } from './access/types'

function Content(props: AccessDialogProps) {
  const { state, labels } = props
  if (state === 'denied') return <p role="alert" className="text-sm text-muted-foreground">{labels.denied}</p>
  if (state === 'failed') {
    return (
      <div role="alert" className="flex flex-col items-start gap-2">
        <p className="text-sm text-destructive">{labels.failed}</p>
        {props.onRetry ? <Button variant="outlined" onClick={props.onRetry}>{labels.retry}</Button> : null}
      </div>
    )
  }
  if (props.density === 'compact') {
    return (
      <div className="flex flex-col gap-3">
        <AddAccessCompact {...props} />
        <AccessEntriesCompact {...props} />
      </div>
    )
  }
  const loading = state === 'loading' && labels.loading
  return (
    <div className={labels.people ? 'flex flex-col gap-4' : undefined}>
      <AddAccess {...props} />
      {loading ? <p className="py-4 text-sm text-muted-foreground">{labels.loading}</p> : <AccessEntries {...props} />}
      {props.children}
    </div>
  )
}

export function AccessDialog(props: AccessDialogProps) {
  const { labels, onClose } = props
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={props.title}
      description={props.description}
      width={520}
      actions={
        <Button variant="filled" onClick={onClose}>
          {labels.done}
        </Button>
      }
    >
      <Content {...props} />
    </Dialog>
  )
}
