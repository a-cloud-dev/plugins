import type { CalendarWatched } from '@/host/api'
import { Button } from '@/ui/Button'
import { Checkbox } from '@/ui/Fields'
import { useEnv } from '../state/env'

const KINDS = ['added', 'changed', 'removed', 'answered'] as const

export type WatchedState = CalendarWatched | 'loading' | 'failed'

type Props = { value: WatchedState; isMine: boolean; onChange: (value: CalendarWatched) => void; onRetry: () => void }

export function WatchedList({ value, isMine, onChange, onRetry }: Props) {
  const { t } = useEnv()
  if (value === 'loading') return <p role="status" className="text-sm text-muted-foreground">{t('cal.loading')}</p>
  if (value === 'failed') {
    return (
      <div role="alert" className="flex items-center justify-between gap-2 text-sm">
        {t('cal.toast.failed')}
        <Button onClick={onRetry}>{t('cal.load.retry')}</Button>
      </div>
    )
  }
  return (
    <div className="grid gap-1">
      {KINDS.filter((kind) => isMine || kind !== 'answered').map((kind) => (
        <Checkbox key={kind} className="w-full" label={t(`cal.watched.${kind}`)} checked={value[kind]} onChange={(event) => onChange({ ...value, [kind]: event.target.checked })} />
      ))}
    </div>
  )
}
