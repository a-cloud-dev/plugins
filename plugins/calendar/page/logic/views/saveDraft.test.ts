import { expect, test } from 'vitest'
import { sayWith } from '@/host/notices'
import { draftFromInterval } from '../state/editorDraft'
import type { CalendarEnv } from '../state/env'
import { saveDraft } from './saveDraft'

test('an event that is gone when its changes are saved is said, not silently dropped', () => {
  const said: string[] = []
  sayWith((message) => said.push(message))
  const draft = { ...draftFromInterval({ start: 0, end: 60, allDay: false }, 'work', 'Call', []), occurrenceId: 'gone' }
  saveDraft(draft, draft, { env: { t: (key: string) => key } as unknown as CalendarEnv, dispatch: () => undefined, occurrences: new Map() })
  expect(said).toEqual(['cal.toast.changed'])
})
