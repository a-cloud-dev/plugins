import { definePlugin, useNarrow, useRef, useState, useVisit, type Json } from '@a-cloud/ui'
import { dayNumberOf, zoneTable } from '@/app/engine/time'
import type { EditorDraft } from '@/app/state/editorDraft'
import { Frame, type Way } from './Frame.tsx'
import { de, en } from './messages.ts'
import { pathOf, type Asked } from './shown.ts'
import { useSuiteState, type CalendarProps } from './suite/env.ts'
import { Suite, type Place } from './suite/Suite.tsx'

const isForFrame = (asked: Asked): boolean => [asked.find, asked.side, asked.settings].some((one) => typeof one === 'string') || asked.view === 'year'

function Calendar(props: CalendarProps) {
  const { settings, asked } = props
  const suite = useSuiteState(props)
  const isNarrow = useNarrow()
  const visit = useVisit()
  const { displayZone, prefs } = suite.env
  const [place, setPlace] = useState<Place>(() => ({ view: isNarrow ? prefs.phoneView : prefs.defaultView === 'year' ? 'month' : prefs.defaultView, day: dayNumberOf(zoneTable(displayZone).instantToLocal(Date.now())) }))
  const [way, setWay] = useState<Way | null>(null)
  const wayOf = (path: string, draft?: EditorDraft): Way => ({ path, view: place.view === '3days' ? 'day' : place.view, day: place.day, isSideOpen: true, draft: (draft ?? null) as Json })
  const path = pathOf(asked)
  const followed = useRef('')
  if (followed.current !== path) {
    followed.current = path
    if (isForFrame(asked)) setWay(wayOf(path))
    else if (settings.defaultView === 'year' && !isNarrow && way === null) setWay({ ...wayOf('/?'), view: 'year' })
  }
  const back = () => {
    setWay(null)
    void visit('get', '/')
  }
  if (way) return <Frame me={props.me} calendars={props.calendars} settings={{ ...settings }} exported={props.exported} seen={props.seen} way={way} onBack={back} />
  return <Suite page={props} suite={suite} place={place} onPlace={setPlace} onFrame={(next, draft) => setWay(wayOf(next, draft))} />
}

definePlugin({ views: { Calendar }, messages: { en, de } })
