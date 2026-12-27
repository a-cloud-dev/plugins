import type { Occurrence } from '@/engine/occurrence'
import { copyOf, draftFromOccurrence, homeFor } from '@/state/editorDraft'
import type { CalendarEnv } from '@/state/env'
import { mayChange } from '@/state/forward'
import { keyOf as taskKeyOf } from '@/state/taskTimes'
import type { PageActions } from '@/views/pageActions'
import { NOWHERE } from './creating.ts'
import { createCardActions } from './doings.ts'
import type { CardActions } from './EventCard.tsx'
import type { Meeting } from './meetings.ts'
import type { Beside } from './useBeside.tsx'
import type { EditorState } from './useEditor.ts'
import type { Files } from './useFiles.ts'
import type { Model } from './useModel.ts'
import type { View } from './useView.ts'
import type { Windows } from './useWindows.ts'

type Params = { env: CalendarEnv; model: Model; view: View; editor: EditorState; actions: PageActions; beside: Beside; files: Files; windows: Windows }

export type Opening = ReturnType<typeof createOpening>

export function createOpening({ env, model, view: { state, dispatch }, editor, actions, beside, files, windows }: Params) {
  const { displayZone, myAddresses } = env
  const isWritable = (home: string) => model.calendars.some(({ id, rights }) => id === home && rights.mayWriteAll)
  const edit = (id: string) => {
    const chosen = model.occurrences.get(id)
    if (chosen && mayChange(chosen) && isWritable(chosen.calendarId)) editor.open(draftFromOccurrence(chosen, displayZone))
  }
  const close = () => {
    dispatch({ type: 'popover', value: null })
    dispatch({ type: 'quick', value: null })
  }
  const passOver = (kind: 'forward' | 'write', occurrence: Occurrence) => {
    close()
    windows.lay({ kind, occurrence })
  }
  return {
    edit,
    close,
    editSelected: () => edit(state.popover?.occurrenceId ?? state.selectedId ?? ''),
    open: (id: string) => {
      const task = model.tasks.get(id)
      if (task) beside.showTask(taskKeyOf(task))
      else actions.open(id, NOWHERE)
    },
    copy: (occurrence: Occurrence) => editor.open(copyOf(occurrence, displayZone, homeFor(model.calendars, occurrence.calendarId), myAddresses)),
    closeEdited: ({ id }: Occurrence) => editor.written?.occurrence?.id === id && editor.close(),
    removeEdited: (occurrence: Occurrence) => {
      actions.requestDelete(occurrence)
      if (occurrence.source.recurrenceRules.length === 0 || occurrence.recurrenceId === null) editor.close()
    },
    cardOf: ({ main }: Meeting): CardActions => ({
      ...createCardActions({ occurrence: main, env, editor, actions }),
      forward: () => passOver('forward', main),
      write: () => passOver('write', main),
      file: (link) => files.giveLink(link, main.eventId),
      close,
    }),
  }
}
