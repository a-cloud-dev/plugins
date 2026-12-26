import type { CalendarSettings } from '@/host/api'
import { Switch, TextField } from '@/ui/Fields'
import { useEnv } from '../state/env'

type Props = { declining: CalendarSettings['declining']; onChange: (declining: CalendarSettings['declining']) => void }

const LONGEST = 500

export function DeclineOutside({ declining, onChange }: Props) {
  const { t, displayZone } = useEnv()
  const zone = displayZone
  return (
    <div className="flex flex-col gap-2">
      <div className="flex min-h-row items-center justify-between gap-3">
        <span className="min-w-0 flex-1 text-sm">
          {t('cal.decline')}
          <span className="block text-xs text-muted-foreground">{t('cal.decline.hint')}</span>
        </span>
        <Switch label={t('cal.decline')} checked={declining !== null} onChange={(isOn) => onChange(isOn ? { zone, note: t('cal.decline.usual') } : null)} />
      </div>
      {declining ? <TextField label={t('cal.decline.note')} value={declining.note} maxLength={LONGEST} onChange={(event) => onChange({ zone, note: event.target.value })} /> : null}
    </div>
  )
}
