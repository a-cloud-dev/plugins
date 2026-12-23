import { useEffect, useReducer, useRef, useState } from 'react'
import type { CalendarSettings, Start } from '@/host/api'
import { useLocale } from '@/host/i18n'
import { hear } from '@/host/link'
import { useDebouncedCallback } from '@/ui/hooks/useDebouncedCallback'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { notifyError } from '@/ui/hooks/snackbar'
import { Toaster } from '@/ui/shadcn/sonner'
import { calendarsApi } from './data/calendars'
import { allIn, loadRange, type Range } from './data/loadRange'
import { loadBusy, loadDirectory } from './data/people'
import { serverPort } from './data/port'
import { settingsApi } from './data/settings'
import type { BusyInterval, Person } from './engine/model'
import { calendarTranslator } from './messages'
import { prefsOf } from './state/prefs'
import { CalendarStore } from './state/store'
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
  const t = calendarTranslator(useLocale())
  const [shared, patch] = useReducer(mergeShared, { reloadKey: 0, directory: [], busy: new Map() })
  const [settings, setSettings] = useState<CalendarSettings>(start.settings)
  const [store] = useState(() => storeOf(start))
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone
  const search = useDebouncedCallback((query: string) => void loadDirectory(zone, query).then((addPeople) => patch({ addPeople }), () => undefined), 250)
  const { me } = start
  const mine: Person = { id: 'me', name: me.name, email: me.addresses[0] ?? me.id, timeZone: zone, workingHours: workingHoursOf(settings.work), hue: 0 }
  const update = (change: Partial<CalendarSettings>) => settingsApi.save({ ...settings, ...change }).then(setSettings)
  const reload = () => {
    store.forget()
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
    return loadRange(fromMs, toMs, (events) => store.mergeEvents(events)).catch(() => notifyError(t('cal.load.failed')))
  }
  useEffect(() => hear('changed', () => {
    void calendarsApi.list().then((calendars) => store.setCalendars(calendars), () => undefined)
    askBusy()
    const { fromMs, toMs } = range.current
    if (toMs > fromMs) void store.refresh(() => allIn(fromMs, toMs)).catch(() => undefined)
  }), [store])
  return (
    <>
      <CalendarPage
        store={store}
        displayZone={zone}
        myAddresses={me.addresses}
        people={[mine, ...shared.directory]}
        busy={shared.busy}
        onSearchPeople={search}
        onBusy={(ids, fromMs, toMs) => {
          asked.current = { ids, span: { fromMs, toMs } }
          askBusy()
        }}
        settings={settings}
        prefs={prefsOf(settings, update)}
        reloadKey={shared.reloadKey}
        onReload={reload}
        onSettings={setSettings}
        initialView={phone ? 'agenda' : settings.defaultView}
        path={start.path}
        onRange={show}
      />
      <DueReminders zone={zone} myAddresses={me.addresses} calendars={start.calendars} />
      <Toaster visibleToasts={1} position={phone ? 'top-center' : 'bottom-left'} />
    </>
  )
}
