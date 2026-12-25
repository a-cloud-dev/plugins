import { useUnsaved } from '@/host/useUnsaved'
import { Button, IconButton } from '@/ui/Button'
import { InlineInput, Properties, Property, RowButton, Select } from '@/ui/kit'
import { Card } from './Card'
import { Dot } from '@/ui/kit/Dot'
import { useEnv } from '../state/env'
import type { CalendarInfo } from '../engine/model'
import { formatLocalDate } from '../engine/time'
import type { QuickParse } from '../nlp/parse'
import { minutesToLabel } from './describe'
import { ruleText } from '../state/repeatText'
import type { Guest } from '../state/editorDraft'
import type { ViewState } from '../state/viewState'
import { onEnter } from './keys'
import { signalFor } from './palette'
import { XIcon } from 'lucide-react'

type Props = {
  quick: NonNullable<ViewState['quick']>
  calendars: readonly CalendarInfo[]
  parsed: QuickParse | null
  guests: readonly Guest[]
  unclear: readonly string[]
  summary: { start: number; end: number; allDay: boolean }
  onTitle: (title: string) => void
  onCalendar: (id: string) => void
  onSave: () => void
  onMore: () => void
  onClose: () => void
}

export function QuickCreate({ quick, calendars, parsed, guests, unclear, summary, onTitle, onCalendar, onSave, onMore, onClose }: Props) {
  const { t, fmt, locale } = useEnv()
  useUnsaved(quick.title.trim() !== '')
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const when = minutesToLabel(summary, fmt)
  return (
    <Card at={quick} side={quick.side} width={416} label={t('cal.add.title')} onClose={onClose}>
        <div className="p-4" onKeyDown={onEnter(onSave)}>
          <div className="flex items-start gap-2">
            <div className="min-w-0 flex-1">
              <InlineInput autoFocus variant="title" width="100%" height={40} label={t('cal.add.title')} placeholder={t('cal.add.title')} value={quick.title} onChange={(event) => onTitle(event.target.value)} />
            </div>
            <IconButton small icon={XIcon} label={t('cal.close')} tip={false} onClick={onClose} />
          </div>
          <div className="mt-2">
            <Properties>
              <Property label={t('cal.time')}><RowButton title={t('cal.moreOptions')} className="-mx-1 w-auto" onClick={onMore}>{when}</RowButton></Property>
              {parsed?.recurrence ? <Property label={t('cal.repeat')}>{ruleText(parsed.recurrence, formatLocalDate(Math.floor(summary.start / 1440)), { t, fmt, locale })}</Property> : null}
              {parsed?.location ? <Property label={t('cal.location')}>{parsed.location}</Property> : null}
              {guests.length > 0 ? <Property label={t('cal.guests')}>{guests.map((guest) => guest.name || guest.email).join(', ')}</Property> : null}
              {unclear.map((name) => <Property key={name} label={name}><span className="text-muted-foreground">{t('cal.guests.several')}</span></Property>)}
              {quick.description ? (
                <Property label={t('cal.description')}>
                  <span className="line-clamp-2 break-all text-muted-foreground">{quick.description}</span>
                </Property>
              ) : null}
              <Property label={t('cal.calendar')}>
                <Select property label={t('cal.calendar')} value={quick.calendarId} onChange={onCalendar} options={writable.map((calendar) => ({ value: calendar.id, label: calendar.name, text: calendar.name, icon: <Dot signal={signalFor(calendar.color)} /> }))} />
              </Property>
            </Properties>
          </div>
          <div className="mt-4 flex justify-end gap-2">
            <Button onClick={onMore}>{t('cal.moreOptions')}</Button>
            <Button variant="filled" onClick={onSave}>
              {t('cal.save')}
            </Button>
          </div>
        </div>
    </Card>
  )
}
