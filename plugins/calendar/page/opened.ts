import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { makeEvent } from '@/engine/build'
import type { CalendarEvent } from '@/engine/model'
import type { Task } from '@/host/api'
import './index.tsx'

const DAY = 86_400
const RIGHTS = { mayReadFreeBusy: true, mayReadItems: true, mayWriteAll: true, mayWriteOwn: true, mayUpdatePrivate: true, mayRSVP: true, mayAdmin: true, mayDelete: true }
const SETTINGS = { weekStart: 1, showWeekends: true, showWeekNumbers: false, work: [], declining: null, secondZone: null, clocks: [], defaultReminder: null, reminders: {}, eventMinutes: 60, quickMeetings: false, hourHeight: 48, defaultView: 'week', phoneView: '3days', clock: 'auto' }

type Given = { asked?: Record<string, string | null>; remembered?: Record<string, boolean>; events?: CalendarEvent[]; tasks?: Task[]; isTwoHomes?: boolean; others?: readonly object[]; narrow?: boolean; isNew?: boolean; work?: readonly { day: number; start: number; end: number }[] }

const wishOf = (data: Visit['data']) => (data?.wish && typeof data.wish === 'object' && !Array.isArray(data.wish) ? data.wish : {})

export const nothing = ({ method, path, data }: Visit): Reply => {
  if (path.startsWith('/tasks')) return { value: method === 'get' ? [] : { title: '', text: '', due: null, rules: [], doneAt: null, ...data, ...wishOf(data) } }
  return { value: method === 'get' ? { events: [], next: null } : { status: 'done', changeId: '1', changes: [], notNotified: [] } }
}

export const today = (after = 0) => new Date(Date.now() + after * DAY * 1000).toISOString().slice(0, 10)

export const home = (id: string, name: string) => ({ id, name, color: id === 'work' ? '#d50000' : '#33691e', kind: 'personal', owner: null, leavable: false, timeZone: null, isVisible: true, feed: null, rights: RIGHTS })

export function open(visit: (visit: Visit) => Reply, isDrawn = true, { asked = {}, remembered = {}, events, tasks = [], isTwoHomes = false, others = [], narrow = false, isNew = false, work = [] }: Given = {}) {
  const now = Math.floor(Date.now() / 1000)
  const event = { ...makeEvent('call', { title: 'Call the harbour', start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC' }), calendarId: 'work' }
  const span = isDrawn ? 60 : 0
  const data = { me: { id: '1', name: 'Mara', addresses: ['mara'], mail: null, isNew }, calendars: [home('work', 'Work'), ...(isTwoHomes ? [home('travel', 'Travel')] : []), ...others], settings: { ...SETTINGS, work }, drawn: { from: now - span * DAY, to: now + span * DAY, range: { events: events ?? [event], next: isDrawn ? null : 'more' } }, tasks, asked, exported: false, seen: 0 }
  return openPage({ view: 'Calendar', data: JSON.parse(JSON.stringify(data)), visit, remembered, narrow })
}

export async function press(page: Awaited<ReturnType<typeof open>>, keys: string) {
  const found = page.all('Hotkey').find(({ props }) => props.keys === keys)
  if (!found) throw new Error(`nothing listens to ${keys}`)
  await page.fire(found, 'press', null)
}
