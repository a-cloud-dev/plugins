import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { useEnv } from '../state/env'

export function DiscardDialog({ onStay, onLeave }: { onStay: () => void; onLeave: () => void }) {
  const { t } = useEnv()
  const actions = (
    <>
      <Button onClick={onStay}>{t('cal.discard.stay')}</Button>
      <Button variant="filled" autoFocus onClick={onLeave}>{t('cal.discard.leave')}</Button>
    </>
  )
  return <Dialog open onOpenChange={(open) => (open ? undefined : onStay())} title={t('cal.discard')} width={400} actions={actions} />
}
