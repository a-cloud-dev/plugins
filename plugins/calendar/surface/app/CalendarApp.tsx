import { useEffect, useReducer, useRef, useState } from 'react'
import type { CalendarSettings, Start } from '@/host/api'
import { hear } from '@/host/link'
import { useDebouncedCallback } from '@/ui/hooks/useDebouncedCallback'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { Toaster } from '@/ui/shadcn/sonner'
import { calendarsApi } from './data/calendars'
import { allIn, loadRange, type Range } from './data/loadRange'
import { loadBusy, loadDirectory } from './data/people'
import { serverPort } from './data/port'
import { settingsApi } from './data/settings'
import { taskPort } from './data/tasks'
import type { BusyInterval, Person } from './engine/model'
import { createLatest, type Loading } from './state/loading'
import { prefsOf } from './state/prefs'
import { CalendarStore } from './state/store'
import { TaskStore } from './state/taskStore'
import { workingHoursOf } from './state/work'
import { DueReminders } from './ui/DueReminders'
import { CalendarPage } from './views/CalendarPage'

type Shared = { reloadKey: number; directory: Person[]; busy: ReadonlyMap<string, readonly BusyInterval[]> }
type SharedChange = Partial<Shared> | { addPeople: Person[] }

function mergeShared(state: Shared, change: SharedChange): Shared {
  if (!('addPeople' in change)) return { ...state, ...change }
  const known = new Set(state.directory.map((person) => person.id))
  return { ...state, directory: [...state.directory, ...change.addPeople.filter((person) => !known.has(person.id))] }
}

function storeOf(start: Start): CalendarStore {
  const store = new CalendarStore([], [], serverPort)
  store.setCalendars(start.calendars)
  return store
}

export function CalendarApp({ start }: { start: Start }) {
  const phone = useIsPhone()
  const [shared, patch] = useReducer(mergeShared, { reloadKey: 0, directory: [], busy: new Map() })
  const [settings, setSettings] = useState<CalendarSettings>(start.settings)
  const [store] = useState(() => storeOf(start))
  const [tasks] = useState(() => new TaskStore(taskPort))
  const [loading, setLoading] = useState<Loading>('loading')
  const [load] = useState(() => createLatest(setLoading))
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone
  const search = useDebouncedCallback((query: string) => void loadDirectory(zone, query).then((addPeople) => patch({ addPeople }), () => undefined), 250)
  const { me } = start
  const mine: Person = { id: 'me', name: me.name, email: me.addresses[0] ?? me.id, timeZone: zone, workingHours: workingHoursOf(settings.work), hue: 0 }
  const update = (change: Partial<CalendarSettings>) => settingsApi.save({ ...settings, ...change }).then(setSettings)
  const reload = () => {
    store.forget()
    void tasks.load()
    patch({ reloadKey: shared.reloadKey + 1 })
  }
  const range = useRef<Range>({ fromMs: 0, toMs: 0 })
  const asked = useRef<{ ids: readonly string[]; span: Range } | null>(null)
  const askBusy = () => {
    const wanted = asked.current
    if (wanted) void loadBusy(wanted.ids, [wanted.span, range.current]).then((busy) => (asked.current === wanted ? patch({ busy }) : undefined), () => patch({ busy: new Map() }))
  }
  const show = ({ fromMs, toMs }: Range) => {
    range.current = { fromMs, toMs }
    askBusy()
    return load(() => loadRange(fromMs, toMs, (events) => store.mergeEvents(events)))
  }
  useEffect(() => void tasks.load(), [tasks])
  useEffect(() => hear('changed', () => {
    void tasks.load()
    void calendarsApi.list().then((calendars) => store.setCalendars(calendars), () => undefined)
    askBusy()
    const { fromMs, toMs } = range.current
    if (toMs > fromMs) void store.refresh(() => allIn(fromMs, toMs)).catch(() => undefined)
  }), [store])
  return (
    <>
      <CalendarPage
        store={store}
        tasks={tasks}
        displayZone={zone}
        myAddresses={me.addresses}
        myMail={me.mail}
        people={[mine, ...shared.directory]}
        busy={shared.busy}
        onSearchPeople={search}
        onBusy={(ids, fromMs, toMs) => {
          asked.current = { ids, span: { fromMs, toMs } }
          askBusy()
        }}
        settings={settings}
        prefs={prefsOf(settings, update)}
        loading={loading}
        reloadKey={shared.reloadKey}
        onReload={reload}
        onSettings={setSettings}
        initialView={phone ? 'agenda' : settings.defaultView}
        path={start.path}
        place={start.place}
        draft={start.draft}
        isNew={me.isNew}
        onRange={show}
      />
      <DueReminders zone={zone} myAddresses={me.addresses} calendars={start.calendars} clock={settings.clock} />
      <Toaster visibleToasts={1} position={phone ? 'top-center' : 'bottom-left'} />
    </>
  )
}
