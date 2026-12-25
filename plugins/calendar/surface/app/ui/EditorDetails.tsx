import { type ComponentProps } from 'react'
import { ChevronDownIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { InlineInput, Property, Select } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import type { CalendarInfo } from '../engine/model'
import type { EditorDraft } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { REPEAT_CHOICES, ruleForChoice } from '../state/repeat'
import { RichEditor } from '../text/RichEditor'
import { colorEntries } from './colors'
import type { EditProps } from './EditorTimes'
import { FileFields } from './Files'
import { signalFor } from './palette'
import { ReminderList } from './ReminderList'
import { RepeatFields } from './RepeatFields'

const CHOICE_WIDTH = 240

function Choice<T extends string>(props: Omit<ComponentProps<typeof Select<T>>, 'field' | 'width'>) {
  return (
    <div className="w-60 max-w-full">
      <Select {...props} field width={CHOICE_WIDTH} />
    </div>
  )
}

export type Repeated = Pick<EditorDraft, 'repeat' | 'startDate' | 'recurrenceRule'>

export function Repeat({ draft, set }: { draft: Repeated; set: (change: Partial<Repeated>) => void }) {
  const { t } = useEnv()
  const label = t('cal.repeat')
  return (
    <Property label={label}>
      <div className="flex w-full flex-col">
        <Choice label={label} value={draft.repeat} options={REPEAT_CHOICES.map((value) => ({ value, label: t(`cal.repeat.${value}`) }))} onChange={(repeat) => set({ repeat, recurrenceRule: ruleForChoice(repeat, draft.startDate, draft.recurrenceRule) })} />
        {draft.repeat === 'custom' && draft.recurrenceRule ? <RepeatFields rule={draft.recurrenceRule} date={draft.startDate} onChange={(recurrenceRule) => set({ recurrenceRule })} /> : null}
      </div>
    </Property>
  )
}

function Home({ draft, set, calendars }: EditProps & { calendars: readonly CalendarInfo[] }) {
  const { t } = useEnv()
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const calendar = writable.find((item) => item.id === draft.calendarId)
  const home = calendar?.color ?? ''
  const trigger = (
    <Button compact aria-label={t('cal.color')} endIcon={ChevronDownIcon}>
      <Dot signal={signalFor(draft.color ?? home)} />
    </Button>
  )
  return (
    <Property label={t('cal.calendar')}>
      <div className="flex w-full items-center gap-2">
        <Choice label={t('cal.calendar')} value={draft.calendarId} options={writable.map((item) => ({ value: item.id, label: item.name, text: item.name, icon: <Dot signal={signalFor(item.color)} /> }))} onChange={(calendarId) => set({ calendarId })} />
        <Menu align="end" trigger={trigger} entries={colorEntries(t, draft.color, home, (color) => set({ color }))} />
      </div>
    </Property>
  )
}

function Access({ draft, set }: EditProps) {
  const { t } = useEnv()
  return (
    <>
      <Property label={t('cal.status')}>
        <Choice label={t('cal.status')} value={draft.busy} options={[{ value: 'busy', label: t('cal.busy') }, { value: 'free', label: t('cal.free') }]} onChange={(busy) => set({ busy })} />
      </Property>
      <Property label={t('cal.visibility')}>
        <Choice label={t('cal.visibility')} value={draft.privacy} options={[{ value: 'public', label: t('cal.visibility.public') }, { value: 'private', label: t('cal.visibility.private') }, { value: 'secret', label: t('cal.visibility.secret') }]} onChange={(privacy) => set({ privacy })} />
      </Property>
    </>
  )
}

function Own({ draft, set, calendars }: EditProps & { calendars: readonly CalendarInfo[] }) {
  const { t } = useEnv()
  return (
    <>
      <Home draft={draft} set={set} calendars={calendars} />
      <Property label={t('cal.notification')}>
        <ReminderList minutes={draft.alerts} allDay={draft.allDay} onChange={(alerts) => set({ alerts })} />
      </Property>
      <Access draft={draft} set={set} />
    </>
  )
}

export function EditorDetails({ draft, set, calendars }: EditProps & { calendars: readonly CalendarInfo[] }) {
  const { t } = useEnv()
  return (
    <>
      <Property label={t('cal.location')}>
        <InlineInput variant="outlined" width="100%" label={t('cal.location')} placeholder={t('cal.location.add')} value={draft.location} onChange={(event) => set({ location: event.target.value })} />
      </Property>
      <Property label={t('cal.description')}>
        <RichEditor label={t('cal.description')} placeholder={t('cal.description.add')} description={draft.description} rich={draft.rich} onChange={set} />
      </Property>
      <FileFields draft={draft} set={set} />
      {draft.isAsGuest ? null : <Own draft={draft} set={set} calendars={calendars} />}
    </>
  )
}
