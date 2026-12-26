import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { RadioList } from '@/ui/RadioList'
import type { Scope } from '../engine/series'
import { useEnv } from '../state/env'
import { onEnter } from './keys'

type Props = { heading: string; choices: readonly Scope[]; onChoose: (scope: Scope) => void; onCancel: () => void }

export function ScopeDialog({ heading, choices, onChoose, onCancel }: Props) {
  const { t } = useEnv()
  const [scope, setScope] = useState<Scope>(choices[0] ?? 'all')
  return (
    <Dialog
      open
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
      <div onKeyDown={onEnter(() => onChoose(scope))}>
        <RadioList label={heading} value={scope} options={choices.map((id) => ({ id, label: t(`cal.scope.${id}`) }))} onChange={setScope} />
      </div>
    </Dialog>
  )
}
