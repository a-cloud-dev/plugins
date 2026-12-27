import { calendarsApi } from '@/app/data/calendars'
import { feedsApi } from '@/app/data/feeds'
import type { Occurrence } from '@/app/engine/occurrence'
import { copyOf, draftFromOccurrence } from '@/app/state/editorDraft'
import type { CalendarEnv } from '@/app/state/env'
import type { createActions } from '@/app/views/pageActions'
import type { CardActions } from './EventCard.tsx'
import type { EditorState } from './useEditor.ts'

type Reached = { env: CalendarEnv; tell: (message: string) => void; retry: () => void }

export function createCalendarActions({ env: { store, t }, tell, retry }: Reached) {
  return {
    reload: async () => {
      store.setCalendars(await calendarsApi.list())
      retry()
    },
    reread: async (id: string) => {
      const read = await feedsApi.read(id).catch(() => null)
      if (read) store.setCalendars(read)
      if (read === null || read.find((one) => one.id === id)?.feed?.failed) return tell(t('cal.sub.failed'))
      retry()
    },
    show: (id: string, isShown: boolean) => {
      store.setCalendarVisible(id, isShown)
      calendarsApi.show(id, isShown).catch(() => tell(t('cal.toast.failed')))
    },
  }
}

type Asked = { occurrence: Occurrence; env: CalendarEnv; editor: EditorState; actions: ReturnType<typeof createActions> }

export function createCardActions({ occurrence, env, editor, actions }: Asked): Omit<CardActions, 'forward' | 'write' | 'file' | 'close'> {
  return {
    edit: () => editor.open(draftFromOccurrence(occurrence, env.displayZone)),
    remove: () => actions.requestDelete(occurrence),
    duplicate: (calendarId) => editor.open(copyOf(occurrence, env.displayZone, calendarId, env.myAddresses)),
    color: (color) => actions.requestEdit('edited', occurrence, { color }),
    answer: (said) => actions.rsvp(occurrence, said),
    accept: (proposed) => actions.accept(occurrence, proposed),
  }
}
