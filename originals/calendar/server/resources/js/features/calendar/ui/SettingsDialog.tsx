import { useReducer, useState } from 'react'
import { router } from '@inertiajs/react'
import type { CalendarSettings } from '@/types/api'
import { Button } from '@/ui/Button'
import { Checkbox, Switch } from '@/ui/Fields'
import { Dialog } from '@/ui/Dialog'
import { Select } from '@/ui/kit/Select'
import { notificationState, requestNotifications, type NotificationState } from '@/ui/hooks/browserNotifications'
import { settingsApi } from '../data/settings'
import { useEnv } from '../state/env'
import { VIEW_ORDER } from '../state/range'

type Props = { settings: CalendarSettings; zones: readonly string[]; onClose: () => void }

const DAYS = [1, 2, 3, 4, 5, 6, 7]
const REMINDERS = [null, 0, 5, 10, 15, 30, 60, 1440]
const merge = (state: CalendarSettings, change: Partial<CalendarSettings>): CalendarSettings => ({ ...state, ...change })

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex min-h-row items-center justify-between gap-3 border-b border-border last:border-b-0">
      <span className="min-w-0 text-sm">{label}</span>
      {children}
    </div>
  )
}

export function SettingsDialog({ settings, zones, onClose }: Props) {
  const { t, fmt } = useEnv()
  const [draft, patch] = useReducer(merge, settings)
  const [permission, setPermission] = useState<NotificationState>(notificationState)
  const day = (iso: number) => fmt.weekdayLong(iso + 3)
  const times = Array.from({ length: 49 }, (_, i) => i * 30)
  const time = (minutes: number) => fmt.hourLabelIn(Date.UTC(2024, 0, 1, 0, minutes), 'UTC')
  const save = () => {
    void settingsApi.save(draft).then(() => {
      router.reload({ only: ['settings'] })
      onClose()
    })
  }
  const toggleDay = (iso: number, on: boolean) => patch({ workDays: DAYS.filter((candidate) => (candidate === iso ? on : draft.workDays.includes(candidate))) })
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('cal.settings.title')}
      width={480}
      focusFirstField={false}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" disabled={draft.workStart >= draft.workEnd} onClick={save}>
            {t('cal.save')}
          </Button>
        </>
      }
    >
      <div className="flex flex-col">
        <Row label={t('cal.settings.defaultView')}>
          <Select field label={t('cal.settings.defaultView')} value={draft.defaultView} width={160} options={VIEW_ORDER.map((view) => ({ value: view, label: t(`cal.view.${view}`) }))} onChange={(defaultView) => patch({ defaultView })} />
        </Row>
        <Row label={t('cal.settings.weekStart')}>
          <Select field label={t('cal.settings.weekStart')} value={String(draft.weekStart)} width={160} options={[1, 6, 7].map((iso) => ({ value: String(iso), label: day(iso) }))} onChange={(value) => patch({ weekStart: Number(value) })} />
        </Row>
        <Row label={t('cal.settings.weekends')}>
          <Switch label={t('cal.settings.weekends')} checked={draft.showWeekends} onChange={(showWeekends) => patch({ showWeekends })} />
        </Row>
        <Row label={t('cal.settings.weekNumbers')}>
          <Switch label={t('cal.settings.weekNumbers')} checked={draft.showWeekNumbers} onChange={(showWeekNumbers) => patch({ showWeekNumbers })} />
        </Row>
        <Row label={t('cal.settings.workStart')}>
          <Select field label={t('cal.settings.workStart')} value={String(draft.workStart)} width={160} options={times.slice(0, 48).map((minutes) => ({ value: String(minutes), label: time(minutes) }))} onChange={(value) => patch({ workStart: Number(value) })} />
        </Row>
        <Row label={t('cal.settings.workEnd')}>
          <Select field label={t('cal.settings.workEnd')} value={String(draft.workEnd)} width={160} options={times.slice(1).map((minutes) => ({ value: String(minutes), label: minutes === 1440 ? time(0) : time(minutes) }))} onChange={(value) => patch({ workEnd: Number(value) })} />
        </Row>
        <div className="flex flex-wrap gap-x-4 gap-y-1 border-b border-border py-2" role="group" aria-label={t('cal.settings.workDays')}>
          {DAYS.map((iso) => (
            <Checkbox key={iso} label={fmt.weekdayShort(iso + 3)} checked={draft.workDays.includes(iso)} onChange={(event) => toggleDay(iso, event.target.checked)} />
          ))}
        </div>
        <Row label={t('cal.zone.second')}>
          <Select field label={t('cal.zone.second')} value={draft.secondZone ?? ''} width={200} options={[{ value: '', label: t('cal.zone.none') }, ...zones.map((zone) => ({ value: zone, label: zone }))]} onChange={(value) => patch({ secondZone: value === '' ? null : value })} />
        </Row>
        <Row label={t('cal.settings.browserAlerts')}>
          {permission === 'granted' ? (
            <span className="text-sm text-muted-foreground">{t('cal.settings.browserAlertsOn')}</span>
          ) : permission === 'unsupported' || permission === 'denied' ? (
            <span className="text-sm text-muted-foreground">{t(permission === 'denied' ? 'cal.settings.browserAlertsDenied' : 'cal.settings.browserAlertsNone')}</span>
          ) : (
            <Button onClick={() => void requestNotifications().then(setPermission)}>{t('cal.settings.browserAlertsAsk')}</Button>
          )}
        </Row>
        <Row label={t('cal.settings.reminder')}>
          <Select
            field
            label={t('cal.settings.reminder')}
            value={String(draft.defaultReminder ?? '')}
            width={160}
            options={REMINDERS.map((minutes) => ({ value: String(minutes ?? ''), label: minutes === null ? t('cal.settings.reminderNone') : minutes === 0 ? t('cal.settings.reminderAtStart') : t('cal.settings.reminderBefore', { minutes }) }))}
            onChange={(value) => patch({ defaultReminder: value === '' ? null : Number(value) })}
          />
        </Row>
      </div>
    </Dialog>
  )
}
