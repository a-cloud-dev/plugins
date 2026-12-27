import { Empty, List, ListItem, SidePanel, Stack } from '@a-cloud/ui'
import { reasonOf, termsOf } from '@/engine/matching'
import type { CalendarInfo } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'
import { useEnv } from '@/state/env'
import { keyOf } from '@/state/taskTimes'
import { dueWords } from '@/state/taskWords'
import type { Task } from '@/host/api'
import { signalFor } from '@/ui/palette'
import type { Signal } from '@/theme/signal'
import { saidOf, whenOf, type Hits } from './useHits.ts'

type Props = { found: Hits; signals: ReadonlyMap<string, Signal>; calendars: readonly CalendarInfo[]; onPick: (found: Occurrence) => void; onTask: (key: string) => void; onClose: () => void }

const LONGEST = 500

export function Found({ found: { text, isRead, events, tasks }, calendars, signals, onPick, onTask, onClose }: Props) {
  const env = useEnv()
  const { t } = env
  const terms = termsOf(text)
  const label = t('cal.search.found', { text: text.slice(0, 100) })
  const homeOf = (id: string) => calendars.find((calendar) => calendar.id === id)?.name ?? ''
  const aboutTask = (task: Task) => saidOf([t('cal.tasks.name'), task.doneAt === null ? '' : t('cal.tasks.group.done'), task.due ? dueWords(task.due, env) : '', homeOf(task.calendarId)])
  return (
    <SidePanel label={label} onClose={onClose}>
      <Stack gap={3}>
        {!isRead && events.length === 0 ? <List loading label={t('cal.loading')} /> : null}
        {isRead && events.length === 0 && tasks.length === 0 ? <Empty icon="search" title={t('cal.search.none')} body={text.slice(0, 100)} /> : null}
        {events.length + tasks.length > 0 ? (
          <List label={label}>
            {tasks.map((task) => <ListItem key={keyOf(task)} title={(task.title || t('cal.noTitle')).slice(0, LONGEST)} struck={task.doneAt !== null} description={aboutTask(task)} leading={[{ kind: 'icon', icon: 'check', label: t('cal.tasks.name'), signal: signals.get(task.calendarId) ?? 'blue' }]} onPress={() => onTask(keyOf(task))} />)}
            {events.map((hit) => <ListItem key={hit.id} title={(hit.title || t('cal.noTitle')).slice(0, LONGEST)} description={saidOf([whenOf(hit, env), hit.location, reasonOf(hit.fields, terms) ?? '', homeOf(hit.calendarId)])} leading={[{ kind: 'icon', icon: 'calendar', label: homeOf(hit.calendarId), signal: hit.color === null ? (signals.get(hit.calendarId) ?? 'blue') : signalFor(hit.color) }]} onPress={() => onPick(hit)} />)}
          </List>
        ) : null}
      </Stack>
    </SidePanel>
  )
}
