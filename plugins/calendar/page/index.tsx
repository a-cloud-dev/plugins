import { definePlugin, useNarrow, useState } from '@a-cloud/ui'
import { dayNumberOf, zoneTable } from '@/engine/time'
import { de, en } from './messages.ts'
import { useSuiteState, type CalendarProps } from './suite/env.ts'
import { BeginEvent } from './begin/BeginEvent.tsx'
import { BeginTask } from './begin/BeginTask.tsx'
import { Suite } from './suite/Suite.tsx'
import type { Place } from './suite/views.ts'

function Calendar(props: CalendarProps) {
  const suite = useSuiteState(props)
  const isNarrow = useNarrow()
  const { displayZone, prefs } = suite.env
  const [place, setPlace] = useState<Place>(() => ({ view: props.asked.view === 'year' ? 'year' : isNarrow ? prefs.phoneView : prefs.defaultView, day: dayNumberOf(zoneTable(displayZone).instantToLocal(Date.now())) }))
  return <Suite page={props} suite={suite} place={place} onPlace={setPlace} />
}

definePlugin({ views: { Calendar, BeginEvent, BeginTask }, messages: { en, de } })
