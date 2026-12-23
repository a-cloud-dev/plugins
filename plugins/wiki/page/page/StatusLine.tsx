import { Button, IconButton, StatusChip, useT } from '@a-cloud/ui'
import { signalOf, statusLabel } from '../shared/status.ts'
import type { Status } from '../shared/types.ts'

export function StatusLine({ status, onChange }: { status: Status | null; onChange?: () => void }) {
  const t = useT()
  if (status === null) {
    return onChange ? (
      <Button variant="text" onPress={onChange}>
        {t('status.add')}
      </Button>
    ) : null
  }
  return (
    <>
      <StatusChip label={statusLabel(t, status)} signal={signalOf(status)} />
      {onChange ? <IconButton icon="edit" label={t('status.change')} onPress={onChange} /> : null}
    </>
  )
}
