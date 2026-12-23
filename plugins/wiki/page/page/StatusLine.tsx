import { IconButton, StatusChip, useT } from '@a-cloud/ui'
import { signalOf, statusLabel } from '../shared/status.ts'
import type { Status } from '../shared/types.ts'

export function StatusLine({ status, onChange }: { status: Status | null; onChange?: () => void }) {
  const t = useT()
  if (status === null) {
    return onChange ? <IconButton icon="flag" label={t('status.add')} onPress={onChange} /> : null
  }
  return (
    <>
      <StatusChip label={statusLabel(t, status)} signal={signalOf(status)} />
      {onChange ? <IconButton icon="edit" label={t('status.change')} onPress={onChange} /> : null}
    </>
  )
}
