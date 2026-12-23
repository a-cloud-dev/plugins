import { notify, notifyError } from '@/ui/hooks/snackbar'
import type { CalendarEnv } from '../state/env'

export function copyText(text: string, t: CalendarEnv['t']): void {
  navigator.clipboard.writeText(text).then(
    () => notify(t('cal.copied')),
    () => notifyError(t('cal.copyFailed')),
  )
}
