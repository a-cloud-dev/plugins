import { useReducer, useState, type ReactNode } from 'react'
import { DownloadIcon, PlusIcon, XIcon } from 'lucide-react'
import { useUnsaved } from '@/host/useUnsaved'
import type { CalendarSettings } from '@/host/api'
import { tell } from '@/host/link'
import { notifyError } from '@/ui/hooks/snackbar'
import { Button, IconButton } from '@/ui/Button'
import { Switch } from '@/ui/Fields'
import { Dialog } from '@/ui/Dialog'
import { Section } from '@/ui/Section'
import { Combobox } from '@/ui/kit'
import { Select } from '@/ui/kit/Select'
import { settingsApi } from '../data/settings'
import { useEnv } from '../state/env'
import { VIEW_ORDER } from '../state/range'
import { reminderText, usualMinutes } from '../state/reminders'
import { isWorkable } from '../state/work'
import { zoneOptions } from '../state/zones'
import { DeclineOutside } from './DeclineOutside'
import { DiscardDialog } from './DiscardDialog'
import { onSaveKeys } from './keys'
import { WorkHours } from './WorkHours'

type Props = { settings: CalendarSettings; zones: readonly string[]; onSaved: (settings: CalendarSettings) => void; onClose: () => void }
type Part = { draft: CalendarSettings; patch: (change: Partial<CalendarSettings>) => void }

const REMINDERS = [null, 0, 5, 10, 15, 30, 60, 1440]
const LENGTHS = [10, 15, 20, 30, 45, 60, 90, 120, 180]
const MOST_CLOCKS = 10
const WIDTH = 220
const merge = (state: CalendarSettings, change: Partial<CalendarSettings>): CalendarSettings => ({ ...state, ...change })

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="flex min-h-row items-center justify-between gap-3 border-b border-border py-1 last:border-b-0">
      <span className="min-w-0 flex-1 text-sm">
        {label}
        {hint ? <span className="block text-xs text-muted-foreground">{hint}</span> : null}
      </span>
      <div className="flex max-w-1/2 shrink-0 justify-end">{children}</div>
    </div>
  )
}

function Looks({ draft, patch }: Part) {
  const { t, fmt } = useEnv()
  return (
    <Section title={t('cal.settings.looks')}>
      <div>
        <Row label={t('cal.settings.defaultView')}>
          <Select field label={t('cal.settings.defaultView')} value={draft.defaultView} width={WIDTH} options={VIEW_ORDER.map((view) => ({ value: view, label: t(`cal.view.${view}`) }))} onChange={(defaultView) => patch({ defaultView })} />
        </Row>
        <Row label={t('cal.settings.weekStart')}>
          <Select field label={t('cal.settings.weekStart')} value={String(draft.weekStart)} width={WIDTH} options={[1, 6, 7].map((iso) => ({ value: String(iso), label: fmt.weekdayLong(iso + 3) }))} onChange={(value) => patch({ weekStart: Number(value) })} />
        </Row>
        <Row label={t('cal.settings.clock')}>
          <Select field label={t('cal.settings.clock')} value={draft.clock} width={WIDTH} options={(['auto', '12', '24'] as const).map((value) => ({ value, label: t(`cal.clock.${value}`) }))} onChange={(clock) => patch({ clock })} />
        </Row>
        <Row label={t('cal.settings.density')}>
          <Select field label={t('cal.settings.density')} value={draft.compact ? 'compact' : 'comfortable'} width={WIDTH} options={(['comfortable', 'compact'] as const).map((value) => ({ value, label: t(`cal.density.${value}`) }))} onChange={(value) => patch({ compact: value === 'compact' })} />
        </Row>
        <Row label={t('cal.settings.weekends')}>
          <Switch label={t('cal.settings.weekends')} checked={draft.showWeekends} onChange={(showWeekends) => patch({ showWeekends })} />
        </Row>
        <Row label={t('cal.settings.weekNumbers')}>
          <Switch label={t('cal.settings.weekNumbers')} checked={draft.showWeekNumbers} onChange={(showWeekNumbers) => patch({ showWeekNumbers })} />
        </Row>
      </div>
    </Section>
  )
}

function Events({ draft, patch }: Part) {
  const env = useEnv()
  const { t } = env
  return (
    <Section title={t('cal.settings.events')}>
      <div>
        <Row label={t('cal.settings.length')}>
          <Select field label={t('cal.settings.length')} value={String(draft.eventMinutes)} width={WIDTH} options={LENGTHS.map((minutes) => ({ value: String(minutes), label: t('cal.minutes', { n: minutes }) }))} onChange={(value) => patch({ eventMinutes: Number(value) })} />
        </Row>
        <Row label={t('cal.settings.quick')} hint={t('cal.settings.quickHint', { minutes: usualMinutes({ ...draft, quickMeetings: true }) })}>
          <Switch label={t('cal.settings.quick')} checked={draft.quickMeetings} onChange={(quickMeetings) => patch({ quickMeetings })} />
        </Row>
        <Row label={t('cal.settings.reminder')} hint={t('cal.settings.reminderHint')}>
          <Select
            field
            label={t('cal.settings.reminder')}
            value={String(draft.defaultReminder ?? '')}
            width={WIDTH}
            options={REMINDERS.map((minutes) => ({ value: String(minutes ?? ''), label: minutes === null ? t('cal.settings.reminderNone') : reminderText(minutes, false, env) }))}
            onChange={(value) => patch({ defaultReminder: value === '' ? null : Number(value) })}
          />
        </Row>
      </div>
    </Section>
  )
}

function Zones({ draft, patch }: Part) {
  const { t, fmt, locale, now } = useEnv()
  const options = zoneOptions(now, locale, fmt)
  const next = options.find(({ value }) => !draft.clocks.includes(value))
  const add = draft.clocks.length < MOST_CLOCKS && next ? <IconButton small icon={PlusIcon} label={t('cal.clocks.add')} onClick={() => patch({ clocks: [...draft.clocks, next.value] })} /> : null
  return (
    <>
      <Section title={t('cal.settings.zones')}>
        <Row label={t('cal.zone.second')}>
          <Combobox label={t('cal.zone.second')} value={draft.secondZone ?? ''} width={WIDTH} options={[{ value: '', label: t('cal.zone.none'), text: t('cal.zone.none') }, ...options]} onChange={(value) => patch({ secondZone: value === '' ? null : value })} />
        </Row>
      </Section>
      <Section title={t('cal.clocks')} hint={t('cal.clocks.hint')} actions={add}>
        <ul className="flex flex-col gap-1">
          {draft.clocks.map((zone, at) => (
            <li key={zone} className="flex items-center gap-1">
              <div className="min-w-0 flex-1"><Combobox label={t('cal.clocks.city')} width="100%" value={zone} options={options} onChange={(value) => patch({ clocks: [...new Set(draft.clocks.map((held, index) => (index === at ? value : held)))] })} /></div>
              <IconButton small icon={XIcon} label={t('cal.clocks.remove')} onClick={() => patch({ clocks: draft.clocks.filter((held) => held !== zone) })} />
            </li>
          ))}
        </ul>
      </Section>
    </>
  )
}

export function SettingsDialog({ settings, onSaved, onClose }: Props) {
  const { t } = useEnv()
  const [draft, patch] = useReducer(merge, settings)
  const [isLeaving, setLeaving] = useState(false)
  const isTouched = JSON.stringify(draft) !== JSON.stringify(settings)
  useUnsaved(isTouched)
  const leave = () => (isTouched ? setLeaving(true) : onClose())
  const save = () => {
    settingsApi.save(draft).then((saved) => {
      onSaved(saved)
      onClose()
    }, () => notifyError(t('cal.toast.failed')))
  }
  const exportAll = () => tell('export', { id: null })
  const isFine = isWorkable(draft.work)
  const actions = (
    <>
      <Button onClick={onClose}>{t('cal.cancel')}</Button>
      <Button variant="filled" disabled={!isFine} onClick={save}>{t('cal.save')}</Button>
    </>
  )
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : leave())} title={t('cal.settings.title')} width={600} fullOnPhone focusFirstField={false} actions={actions} onKeyDown={onSaveKeys(() => (isFine ? save() : undefined))}>
      <div className="flex flex-col gap-6">
        <Looks draft={draft} patch={patch} />
        <Events draft={draft} patch={patch} />
        <Section title={t('cal.settings.work')} hint={t('cal.settings.workHint')}>
          <WorkHours work={draft.work} onChange={(work) => patch({ work })} />
          <DeclineOutside declining={draft.declining} onChange={(declining) => patch({ declining })} />
          {isFine ? null : <p role="alert" className="text-sm text-destructive">{t('cal.work.wrong')}</p>}
        </Section>
        <Zones draft={draft} patch={patch} />
        <Section title={t('cal.export.all')} hint={t('cal.export.allHint')}>
          <Button variant="outlined" icon={DownloadIcon} onClick={exportAll}>{t('cal.export.start')}</Button>
        </Section>
      </div>
      {isLeaving ? <DiscardDialog onStay={() => setLeaving(false)} onLeave={onClose} /> : null}
    </Dialog>
  )
}
