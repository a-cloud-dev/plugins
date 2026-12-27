import { useCall, useLocale, useState } from '@a-cloud/ui'
import { taskPort } from '@/app/data/tasks'
import { serverPort } from '@/app/data/port'
import { settingsApi } from '@/app/data/settings'
import type { CalendarInfo } from '@/app/engine/model'
import { calendarTranslator } from '@/app/messages'
import type { CalendarEnv } from '@/app/state/env'
import { prefsOf } from '@/app/state/prefs'
import { CalendarStore } from '@/app/state/store'
import { TaskStore } from '@/app/state/taskStore'
import { workingHoursOf } from '@/app/state/work'
import type { CalendarSettings, Me, Task } from '@/host/api'
import { speak } from '@/host/i18n'
import { sayWith, type NoticeOptions } from '@/host/notices'
import { clockLocale, makeFormatter } from '@/ui/schedule/format'
import type { Asked } from '../shown.ts'
import { useMinute } from './clock.ts'
import type { Drawn } from './kept.ts'
import { linkTo } from './link.ts'

export type CalendarProps = { me: Me; calendars: CalendarInfo[]; settings: CalendarSettings; drawn: Drawn; tasks: Task[]; asked: Asked; exported: boolean; seen: number }
type Act = NoticeOptions['action']
export type Told = { at: number; message: string; action?: Act; second?: Act }

const NOBODY = new Map<string, never>()

export type SuiteState = { env: CalendarEnv; isUnsaved: boolean; told: Told | null; tell: (message: string, action?: Act, second?: Act) => void }

export function useSuiteState({ me, calendars, settings: first, drawn, tasks }: CalendarProps): SuiteState {
  const call = useCall()
  const locale = useLocale().startsWith('de') ? 'de' : 'en'
  const now = useMinute()
  const [isUnsaved, setUnsaved] = useState(false)
  const [told, setTold] = useState<Told | null>(null)
  const [settings, setSettings] = useState(first)
  const [held] = useState(() => {
    speak(locale)
    linkTo(call, setUnsaved)
    const tell = (message: string, action?: Act, second?: Act) => setTold((before) => ({ at: (before?.at ?? 0) + 1, message, action, second }))
    sayWith((message, options) => tell(message, options?.action))
    return { store: new CalendarStore(drawn.range.events, calendars, serverPort), tasks: new TaskStore(taskPort, tasks), tell }
  })
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone
  const update = async (change: Partial<CalendarSettings>) => {
    setSettings({ ...settings, ...change })
    try {
      await settingsApi.save({ ...settings, ...change })
    } catch (error) {
      setSettings(settings)
      throw error
    }
  }
  const env: CalendarEnv = {
    store: held.store,
    tasks: held.tasks,
    displayZone: zone,
    myAddresses: me.addresses,
    myMail: me.mail,
    people: [{ id: 'me', name: me.name, email: me.addresses[0] ?? me.id, timeZone: zone, workingHours: workingHoursOf(settings.work), hue: 0 }],
    busy: NOBODY,
    weekStart: settings.weekStart,
    locale,
    t: calendarTranslator(locale),
    fmt: makeFormatter(clockLocale(locale, settings.clock), zone),
    now,
    prefs: prefsOf(settings, update),
    reload: () => undefined,
  }
  return { env, isUnsaved, told, tell: held.tell }
}
