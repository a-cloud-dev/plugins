import { definePlugin, useNarrow, useState } from '@a-cloud/ui'
import { dayNumberOf, zoneTable } from '@/app/engine/time'
import { de, en } from './messages.ts'
import { useSuiteState, type CalendarProps } from './suite/env.ts'
import { Suite, type Place } from './suite/Suite.tsx'

function Calendar(props: CalendarProps) {
  const suite = useSuiteState(props)
  const isNarrow = useNarrow()
  const { displayZone, prefs } = suite.env
  const [place, setPlace] = useState<Place>(() => ({ view: props.asked.view === 'year' ? 'year' : isNarrow ? prefs.phoneView : prefs.defaultView, day: dayNumberOf(zoneTable(displayZone).instantToLocal(Date.now())) }))
  return <Suite page={props} suite={suite} place={place} onPlace={setPlace} />
}

definePlugin({ views: { Calendar }, messages: { en, de } })
