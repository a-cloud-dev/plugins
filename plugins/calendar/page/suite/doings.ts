import { calendarsApi } from '@/data/calendars'
import { feedsApi } from '@/data/feeds'
import type { CalendarInfo } from '@/engine/model'
import { isMe } from '@/engine/identity'
import type { Occurrence } from '@/engine/occurrence'
import { copyOf, draftFromOccurrence } from '@/state/editorDraft'
import type { CalendarEnv } from '@/state/env'
import { saidAgain } from '@/state/proposal'
import type { PageActions } from '@/views/pageActions'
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
    paint: async ({ id, name }: CalendarInfo, color: string) => {
      const { calendars } = store.getState()
      store.setCalendars(calendars.map((calendar) => (calendar.id === id ? { ...calendar, color } : calendar)))
      await calendarsApi.update(id, { name, color }).catch(() => {
        store.setCalendars(store.getState().calendars.map((calendar) => (calendar.id === id ? { ...calendar, color: calendars.find((old) => old.id === id)?.color ?? color } : calendar)))
        tell(t('cal.toast.failed'))
      })
    },
    show: (id: string, isShown: boolean) => {
      store.setCalendarVisible(id, isShown)
      calendarsApi.show(id, isShown).catch(() => tell(t('cal.toast.failed')))
    },
  }
}

type Asked = { occurrence: Occurrence; env: CalendarEnv; editor: EditorState; actions: PageActions }

export function createCardActions({ occurrence, env, editor, actions }: Asked): Omit<CardActions, 'forward' | 'write' | 'file' | 'close'> {
  return {
    edit: () => editor.open(draftFromOccurrence(occurrence, env.displayZone)),
    remove: () => actions.requestDelete(occurrence),
    duplicate: (calendarId) => editor.open(copyOf(occurrence, env.displayZone, calendarId, env.myAddresses)),
    color: (color) => actions.paint(occurrence, color),
    answer: (said) => actions.rsvp(occurrence, said),
    answerAgain: (status) => actions.rsvp(occurrence, saidAgain(status, occurrence, (email) => isMe(env.myAddresses, email))),
    accept: (proposed) => actions.accept(occurrence, proposed),
  }
}
