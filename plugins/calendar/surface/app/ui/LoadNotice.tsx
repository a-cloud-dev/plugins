import { RotateCcwIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { useEnv } from '../state/env'
import type { Loading } from '../state/loading'

export function LoadNotice({ state, onRetry }: { state: Loading; onRetry: () => void }) {
  const { t } = useEnv()
  if (state === 'loading') {
    return (
      <div role="progressbar" aria-label={t('cal.loading')} className="relative h-0 shrink-0">
        <div className="absolute inset-x-0 top-0 z-10 h-0.5 animate-pulse bg-primary [animation-delay:300ms]" />
      </div>
    )
  }
  if (state === 'ready') return null
  return (
    <div role="alert" className="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b border-border bg-destructive/10 px-3 py-1.5 text-sm">
      <span className="min-w-0">{t('cal.load.failed')}</span>
      <Button compact variant="neutral" icon={RotateCcwIcon} onClick={onRetry}>{t('cal.load.retry')}</Button>
    </div>
  )
}
