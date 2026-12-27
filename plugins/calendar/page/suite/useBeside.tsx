import { useNarrow, useState } from '@a-cloud/ui'
import type { Occurrence } from '@/app/engine/occurrence'
import { zoneTable } from '@/app/engine/time'
import { parseQuick } from '@/app/nlp/parse'
import { draftFromInterval, homeFor } from '@/app/state/editorDraft'
import type { CalendarEnv } from '@/app/state/env'
import { remindersFor } from '@/app/state/reminders'
import type { TaskActions } from '@/app/state/taskActions'
import { isSearched } from '@/app/state/useFound'
import { FindTime } from './FindTime.tsx'
import { Found } from './Found.tsx'
import { Settings } from './Settings.tsx'
import { Tasks } from './Tasks.tsx'
import { TimeSpent } from './TimeSpent.tsx'
import { Trash } from './Trash.tsx'
import type { EditorState } from './useEditor.ts'
import { useFindTime, type FindTime as Finding } from './useFindTime.ts'
import type { Model } from './useModel.ts'
import type { Range } from './views.ts'

export const PANELS = ['findTime', 'tasks', 'trash', 'spent', 'settings'] as const

export type Panel = (typeof PANELS)[number] | 'search'
type Params = {
  env: CalendarEnv
  model: Model
  range: Range
  day: number
  editor: EditorState
  taskActions: TaskActions
  tell: (message: string) => void
  onExport: () => void
  goto: (day: number) => void
  onPick: (found: Occurrence) => void
}

export type Beside = {
  panel: ReturnType<typeof Tasks> | null
  lanes: Finding['lanes']
  interval: Finding['interval']
  isBySide: boolean
  putBySide: Finding['putBySide']
  isUnsaved: boolean
  toggle: (what: Panel) => void
  asked: string
  search: (text: string) => void
  typed: (text: string) => void
  showTask: (key: string) => void
}

export function useBeside({ env, model, range, day, editor, taskActions, tell, goto, onExport, onPick }: Params): Beside {
  const { displayZone, locale, prefs } = env
  const { calendars, signals } = model
  const isNarrow = useNarrow()
  const [shown, setShown] = useState<Panel | null>(null)
  const [chosen, setChosen] = useState<string | null>(null)
  const [typed, setTyped] = useState('')
  const [asked, setAsked] = useState('')
  const { written } = editor
  const what = written ? null : shown
  const found = useFindTime({ env, model, range, isOpen: what === 'findTime', onDay: (next) => (next >= range.fromDay && next < range.toDay ? undefined : goto(next)) })
  const isBySide = found.isBySide && !isNarrow
  const home = homeFor(calendars, '')
  const close = () => setShown(null)
  const leaveSearch = () => {
    setAsked('')
    close()
  }
  const show = (next: Panel | null, task: string | null = null) => {
    if (written) editor.leave()
    if (next !== 'search') setAsked('')
    setShown(next)
    setChosen(task)
  }
  const create = () => {
    if (!found.interval) return
    close()
    editor.open({ ...draftFromInterval(found.interval, home, '', [...found.wish.guests]), alerts: remindersFor(prefs, home, false) })
  }
  const parse = (text: string) => parseQuick(text, zoneTable(displayZone).instantToLocal(env.now), locale, true)
  const panels = {
    findTime: () => <FindTime found={found} isBySide={isBySide} onCreate={create} onClose={close} />,
    tasks: () => <Tasks calendars={calendars} signals={signals} chosen={chosen} home={home} typed={typed} actions={taskActions} parse={parse} onType={setTyped} onChoose={setChosen} onClose={close} />,
    spent: () => <TimeSpent calendars={calendars} signals={signals} day={day} onClose={close} />,
    settings: () => <Settings onChange={(change) => void prefs.update(change).catch(() => tell(env.t('cal.toast.failed')))} onExport={onExport} onClose={close} />,
    trash: () => <Trash tell={tell} onClose={close} />,
    search: () => <Found text={asked} calendars={calendars} signals={signals} onPick={onPick} onTask={(key) => show('tasks', key)} onClose={leaveSearch} />,
  }
  const search = (text: string) => {
    setAsked(text)
    if (!isSearched(text)) return what === 'search' ? close() : undefined
    show('search')
  }
  return {
    panel: what === null ? null : panels[what](),
    lanes: found.lanes,
    interval: found.interval,
    isBySide,
    putBySide: found.putBySide,
    isUnsaved: typed.trim() !== '',
    toggle: (next) => show(what === next ? null : next),
    asked,
    search,
    typed: (text) => (written ? setAsked(text) : search(text)),
    showTask: (key) => show('tasks', key),
  }
}
