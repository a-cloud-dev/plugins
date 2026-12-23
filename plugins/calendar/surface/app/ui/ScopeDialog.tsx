import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { RadioList } from '@/ui/RadioList'
import { useEnv } from '../state/env'
import type { Scope } from '../engine/series'

type Props = { open: boolean; heading: string; onChoose: (scope: Scope) => void; onCancel: () => void }

export function ScopeDialog({ open, heading, onChoose, onCancel }: Props) {
  const { t } = useEnv()
  const [scope, setScope] = useState<Scope>('this')
  return (
    <Dialog
      open={open}
      onOpenChange={(next) => !next && onCancel()}
      title={heading}
      width={440}
      actions={
        <>
          <Button onClick={onCancel}>{t('cal.cancel')}</Button>
          <Button variant="filled" onClick={() => onChoose(scope)}>
            {t('cal.scope.confirm')}
          </Button>
        </>
      }
    >
      <RadioList label={heading} value={scope} options={(['this', 'following', 'all'] as const).map((id) => ({ id, label: t(`cal.scope.${id}`) }))} onChange={setScope} />
    </Dialog>
  )
}
