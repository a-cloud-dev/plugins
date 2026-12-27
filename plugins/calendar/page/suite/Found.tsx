import { Empty, List, ListItem, SidePanel, Stack, Text } from '@a-cloud/ui'
import { reasonOf, termsOf } from '@/app/engine/matching'
import type { CalendarInfo } from '@/app/engine/model'
import type { Occurrence } from '@/app/engine/occurrence'
import { useEnv, useTaskState } from '@/app/state/env'
import { keyOf, tasksAbout } from '@/app/state/taskTimes'
import { dueWords } from '@/app/state/taskWords'
import { useFound } from '@/app/state/useFound'
import type { Task } from '@/host/api'
import { signalFor } from '@/app/ui/palette'
import type { Signal } from '@/ui/theme/signal'
import { meetingsOf } from './meetings.ts'

type Props = { text: string; signals: ReadonlyMap<string, Signal>; calendars: readonly CalendarInfo[]; onPick: (found: Occurrence) => void; onTask: (key: string) => void; onClose: () => void }

const MOST_TASKS = 20
const LONGEST = 500

export function Found({ text, calendars, signals, onPick, onTask, onClose }: Props) {
  const env = useEnv()
  const { t, fmt, tasks: store, displayZone, now } = env
  const { tasks: all } = useTaskState(store)
  const found = useFound(text)
  const isRead = found?.text === text
  const tasks = tasksAbout(all, text, displayZone, now).slice(0, MOST_TASKS)
  const hits = meetingsOf(found?.hits ?? [], new Map(calendars.map((calendar) => [calendar.id, calendar]))).map(({ main }) => main)
  const terms = termsOf(text)
  const homeOf = (id: string) => calendars.find((calendar) => calendar.id === id)?.name ?? ''
  const said = (parts: readonly string[]) => parts.filter(Boolean).join(' · ').slice(0, LONGEST)
  const whenOf = (hit: Occurrence) => (hit.allDay ? fmt.dayMedium(hit.startDay) : `${fmt.dayMedium(hit.startDay)}, ${fmt.time(hit.startMs)}`)
  const aboutTask = (task: Task) => said([t('cal.tasks.name'), task.doneAt === null ? '' : t('cal.tasks.group.done'), task.due ? dueWords(task.due, env) : '', homeOf(task.calendarId)])
  return (
    <SidePanel label={t('cal.search.found', { text: text.slice(0, 100) })} onClose={onClose}>
      <Stack gap={3}>
        {!isRead && hits.length === 0 ? <Text tone="muted">{t('cal.loading')}</Text> : null}
        {isRead && hits.length === 0 && tasks.length === 0 ? <Empty icon="search" title={t('cal.search.none')} body={text.slice(0, 100)} /> : null}
        {hits.length + tasks.length > 0 ? (
          <List label={t('cal.search.found', { text: text.slice(0, 100) })}>
            {tasks.map((task) => <ListItem key={keyOf(task)} title={(task.title || t('cal.noTitle')).slice(0, LONGEST)} struck={task.doneAt !== null} description={aboutTask(task)} leading={[{ kind: 'icon', icon: 'check', label: t('cal.tasks.name'), signal: signals.get(task.calendarId) ?? 'blue' }]} onPress={() => onTask(keyOf(task))} />)}
            {hits.map((hit) => <ListItem key={hit.id} title={(hit.title || t('cal.noTitle')).slice(0, LONGEST)} description={said([whenOf(hit), hit.location, reasonOf(hit.fields, terms) ?? '', homeOf(hit.calendarId)])} leading={[{ kind: 'icon', icon: 'calendar', label: homeOf(hit.calendarId), signal: hit.color === null ? (signals.get(hit.calendarId) ?? 'blue') : signalFor(hit.color) }]} onPress={() => onPick(hit)} />)}
          </List>
        ) : null}
      </Stack>
    </SidePanel>
  )
}
