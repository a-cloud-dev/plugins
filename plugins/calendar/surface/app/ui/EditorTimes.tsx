import { Switch } from '@/ui/Fields'
import { DateField, Property, TimeField } from '@/ui/kit'
import { formatTimeText, parseTimeText } from '@/ui/kit/dateText'
import { endAfter, isBackwards, withStart, type EditorDraft } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { clockOf } from './clock'
import { ZoneField } from './ZoneField'

export type EditProps = { draft: EditorDraft; set: (patch: Partial<EditorDraft>) => void }
type MomentProps = { allDay: boolean; label: string; date: string; time: string; min?: string; isWrong?: boolean; onDate: (date: string) => void; onTime: (time: string) => void }

const TIME_BOX = 'w-28 [&_[data-slot=menu-trigger]]:w-full [&_[data-slot=menu-trigger]>span]:w-full'

function Moment({ allDay, label, date, time, min, isWrong, onDate, onTime }: MomentProps) {
  const { t, fmt, locale } = useEnv()
  return (
    <Property label={label}>
      <div className="flex flex-wrap items-center gap-2">
        <div className="w-36">
          <DateField compact locale={locale} label={label} openLabel={label} min={min} value={date} onChange={(next) => next && onDate(next)} />
        </div>
        {allDay ? null : (
          <div className={TIME_BOX}>
            <TimeField {...clockOf(fmt)} label={`${label} · ${t('cal.time')}`} value={parseTimeText(time)} onChange={(minutes) => onTime(formatTimeText(minutes))} />
          </div>
        )}
        {isWrong ? <p role="alert" className="text-sm text-destructive">{t('cal.backwards')}</p> : null}
      </div>
    </Property>
  )
}

export function EditorTimes({ draft, set }: EditProps) {
  const { t } = useEnv()
  const { allDay } = draft
  return (
    <>
      <Moment allDay={allDay} label={t('cal.start')} date={draft.startDate} time={draft.startTime} onDate={(startDate) => set(withStart(draft, { startDate }))} onTime={(startTime) => set(withStart(draft, { startTime }))} />
      <Moment allDay={allDay} label={t('cal.end')} isWrong={isBackwards(draft)} date={draft.endDate} time={draft.endTime} min={draft.endZone ? undefined : draft.startDate} onDate={(endDate) => (draft.endZone || endDate >= draft.startDate) && set({ endDate })} onTime={(endTime) => set(endAfter(draft, endTime))} />
      <Property label={t('cal.allDay')}>
        <Switch label={t('cal.allDay')} checked={allDay} onChange={(next) => set({ allDay: next })} />
      </Property>
      {allDay ? null : <Property label={t('cal.zone')}><ZoneField draft={draft} onChange={set} /></Property>}
    </>
  )
}
