import { useNarrow, useState } from '@a-cloud/ui'
import type { Occurrence } from '@/engine/occurrence'
import { dayOfIso, zoneTable } from '@/engine/time'
import { parseQuick } from '@/nlp/parse'
import { spanOfInterval } from '@/schedule/items'
import { draftFromInterval, homeFor } from '@/state/editorDraft'
import type { Interval } from '@/schedule/types'
import type { CalendarEnv } from '@/state/env'
import { remindersFor } from '@/state/reminders'
import type { TaskActions } from '@/state/taskActions'
import { isSearched } from '@/state/useFound'
import { eventIn } from './findTime.ts'
import { FindTime } from './FindTime.tsx'
import { FindForForm } from './FindForForm.tsx'
import { Found } from './Found.tsx'
import { Settings } from './Settings.tsx'
import { Tasks } from './Tasks.tsx'
import { TimeSpent } from './TimeSpent.tsx'
import { Trash } from './Trash.tsx'
import type { EditorState } from './useEditor.ts'
import { offeredFrom, useHits, type Hits, type Offered } from './useHits.ts'
import { useFindTime, type FindTime as Finding } from './useFindTime.ts'
import type { Model } from './useModel.ts'
import type { Range } from './views.ts'

export type TaskBeside = Pick<Parameters<typeof Tasks>[0], 'chosen' | 'onChoose' | 'onDraft'> & { typed: string; onType: (text: string) => void }

export type Help = Pick<Finding, 'times' | 'next'> & { take: (interval: Interval) => void; find: () => void }

export const PANELS = ['findTime', 'tasks', 'trash', 'spent', 'settings'] as const

export type PanelKind = (typeof PANELS)[number] | 'search'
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
  panel: ReturnType<typeof Panel> | null
  isFinding: boolean
  help: Help
  lanes: Finding['lanes']
  interval: Finding['interval']
  isBySide: boolean
  putBySide: Finding['putBySide']
  isUnsaved: boolean
  toggle: (what: PanelKind) => void
  asked: string
  offered: Offered
  search: (text: string) => void
  typed: (text: string) => void
  showTask: (key: string) => void
  tasks: TaskBeside
  close: () => void
  isTasksOpen: boolean
}

type PanelProps = Pick<Params, 'env' | 'model' | 'day' | 'editor' | 'taskActions' | 'tell' | 'onExport' | 'onPick'> & {
  what: PanelKind
  found: Finding
  isBySide: boolean
  hits: Hits
  tasks: TaskBeside
  onTask: (key: string) => void
  onClose: () => void
}

function Panel({ what, env, model: { calendars, signals, lists }, day, editor, taskActions, tell, onExport, onPick, found, isBySide, hits, tasks, onTask, onClose }: PanelProps) {
  const { displayZone, locale, prefs, now, t } = env
  const home = homeFor(calendars, '')
  const create = () => {
    if (!found.interval) return
    onClose()
    editor.open({ ...draftFromInterval(found.interval, home, '', [...found.wish.guests]), alerts: remindersFor(prefs, home, false) })
  }
  const parse = (text: string) => parseQuick(text, zoneTable(displayZone).instantToLocal(now), locale, true)
  if (what === 'findTime') return <FindTime found={found} isBySide={isBySide} onCreate={create} onClose={onClose} />
  if (what === 'tasks') return <Tasks chosen={tasks.chosen} onChoose={tasks.onChoose} onDraft={tasks.onDraft} line={{ typed: tasks.typed, onType: tasks.onType, parse }} lists={lists} signals={signals} home={home} actions={taskActions} onClose={onClose} />
  if (what === 'spent') return <TimeSpent calendars={calendars} signals={signals} day={day} onClose={onClose} />
  if (what === 'settings') return <Settings onChange={(change) => void prefs.update(change).catch(() => tell(t('cal.toast.failed')))} onExport={onExport} onClose={onClose} />
  if (what === 'trash') return <Trash tell={tell} onClose={onClose} />
  return <Found found={hits} calendars={calendars} signals={signals} onPick={onPick} onTask={onTask} onClose={onClose} />
}

export function useBeside({ env, model, range, day, editor, taskActions, tell, goto, onExport, onPick }: Params): Beside {
  const isNarrow = useNarrow()
  const [shown, setShown] = useState<PanelKind | null>(null)
  const [chosen, setChosen] = useState<string | null>(null)
  const [typed, setTyped] = useState('')
  const [asked, setAsked] = useState('')
  const [isTaskUnsaved, setTaskUnsaved] = useState(false)
  const [findingFor, setFindingFor] = useState<number | null>(null)
  const { written } = editor
  const hits = useHits(env, model.calendars, asked)
  const isFinding = written !== null && findingFor === editor.round && !editor.isAsking
  const what = written ? null : shown
  const found = useFindTime({ env, model, range, isOpen: isFinding || what === 'findTime', event: written ? eventIn(written.draft, written.base, env.displayZone) : null, onDay: (next) => showDay(next) })
  const isBySide = found.isBySide && !isNarrow
  const close = () => setShown(null)
  const showDay = (next: number) => (next >= range.fromDay && next < range.toDay ? undefined : goto(next))
  const take = (interval: Interval) => {
    setFindingFor(null)
    editor.place(spanOfInterval(interval, env.displayZone))
    showDay(Math.floor(interval.start / 1440))
  }
  const find = () => {
    setFindingFor(editor.round)
    if (written) goto(dayOfIso(written.draft.startDate))
  }
  const show = (next: PanelKind | null, task: string | null = null) => {
    const turn = () => {
      if (next !== 'search') setAsked('')
      setShown(next)
      setChosen(task)
    }
    setFindingFor(null)
    if (written) editor.leave(turn)
    else turn()
  }
  const pick = (hit: Occurrence) => {
    setAsked('')
    onPick(hit)
  }
  const search = (text: string) => {
    setAsked(text)
    if (!isSearched(text)) return what === 'search' ? close() : undefined
    show('search')
  }
  const leaveSearch = () => {
    setAsked('')
    close()
  }
  const tasks = { typed, chosen, onType: setTyped, onChoose: setChosen, onDraft: setTaskUnsaved }
  const panel = isFinding ? <FindForForm written={written} editor={editor} found={found} isBySide={isBySide} onTake={take} onClose={() => setFindingFor(null)} /> : null
  return {
    isFinding,
    help: { times: found.times, next: found.next, take, find },
    panel: panel ?? (what === null ? null : <Panel what={what} {...{ env, model, day, editor, taskActions, tell, onExport, onPick, found, isBySide, hits, tasks }} onTask={(key) => show('tasks', key)} onClose={what === 'search' ? leaveSearch : close} />),
    lanes: found.lanes,
    interval: found.interval,
    isBySide,
    putBySide: found.putBySide,
    isUnsaved: typed.trim() !== '' || isTaskUnsaved,
    toggle: (next) => show(what === next ? null : next),
    asked,
    offered: offeredFrom(hits, env, model.signals, { onEvent: pick, onTask: (key) => show('tasks', key) }),
    search,
    typed: (text) => (what === 'search' ? search(text) : setAsked(text)),
    showTask: (key) => show('tasks', key),
    tasks,
    close,
    isTasksOpen: what === 'tasks',
  }
}
