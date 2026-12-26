import { useState } from 'react'
import { Button } from '@/ui/Button'
import { DateField, TimeField } from '@/ui/kit'
import type { Proposed } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { MS_DAY, zoneTable } from '../engine/time'
import { useEnv, type CalendarEnv } from '../state/env'
import { daysOf, proposedAt, wishOf } from '../state/proposal'
import { clockOf } from './clock'

export function proposedText(proposed: Proposed, { fmt, displayZone }: CalendarEnv, allDay: boolean): string {
  const { start, end } = proposed
  if (allDay) {
    const { startDay, endDay } = daysOf(proposed)
    return fmt.dateTimeRange(start * 1000, end * 1000, true, startDay, endDay)
  }
  const day = (seconds: number) => Math.floor(zoneTable(displayZone).instantToLocal(seconds * 1000) / MS_DAY)
  return fmt.dateTimeRange(start * 1000, end * 1000, false, day(start), day(end))
}

type Props = { occurrence: Occurrence; proposed: Proposed | null; onPropose: (proposed: Proposed | null) => void }

export function Propose({ occurrence, proposed, onPropose }: Props) {
  const env = useEnv()
  const { t, fmt, locale, displayZone } = env
  const [wish, setWish] = useState<ReturnType<typeof wishOf> | null>(null)
  if (wish === null) {
    return (
      <div className="flex flex-wrap items-center justify-between gap-2">
        {proposed ? <span className="min-w-0 text-sm text-muted-foreground">{t('cal.propose.mine', { when: proposedText(proposed, env, occurrence.allDay) })}</span> : null}
        <Button onClick={() => (proposed ? onPropose(null) : setWish(wishOf(occurrence, displayZone)))}>{t(proposed ? 'cal.propose.withdraw' : 'cal.propose')}</Button>
      </div>
    )
  }
  const next = proposedAt(wish, occurrence, displayZone)
  const send = () => {
    if (!next) return
    setWish(null)
    onPropose(next)
  }
  return (
    <div role="group" aria-label={t('cal.propose')} className="flex flex-wrap items-center gap-2">
      <div className="w-36">
        <DateField compact locale={locale} label={t('cal.propose.day')} openLabel={t('cal.propose.day')} value={wish.date} onChange={(date) => date && setWish({ ...wish, date })} />
      </div>
      {occurrence.allDay ? null : (
        <div className="w-28 [&_[data-slot=menu-trigger]]:w-full [&_[data-slot=menu-trigger]>span]:w-full">
          <TimeField {...clockOf(fmt)} label={t('cal.propose.time')} value={wish.minutes} onChange={(minutes) => setWish({ ...wish, minutes })} />
        </div>
      )}
      <Button disabled={next === null} onClick={send}>{t('cal.propose.send')}</Button>
      <Button onClick={() => setWish(null)}>{t('cal.cancel')}</Button>
    </div>
  )
}
