import { Section, SidePanel, Text, useEffect, useState, useT, useVisit } from '@a-cloud/ui'
import { EventList } from './EventList.tsx'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { Event, Events, Outcome } from '../shared/types.ts'

export function PersonHistory({ id, version, act, onClose }: { id: number; version: string; act: Act; onClose: () => void }) {
  const t = useT()
  const visit = useVisit()
  const [events, setEvents] = useState<Event[] | null>(null)
  useEffect(() => {
    void act.ask<Pick<Events, 'rows'>>(`/c/${id}/history`, { rows: [] }).then(({ rows }) => setEvents(rows))
  }, [id, version])
  const restore = async (event: Event) => {
    const done = await act.tell<Outcome>('/restore', { ids: [event.id] }, ({ restored }) => t(restored > 0 ? 'restore.done' : 'restore.none'))
    if (done) await visit('get', `/c/${id}`)
  }
  return (
    <SidePanel label={t('nav.history')} onClose={onClose}>
      <Section title={t('nav.history')}>
        <Text tone="muted" size="small">
          {fill(t('history.keep'), { n: 30 })}
        </Text>
        {events === null ? <Text tone="muted">{t('loading')}</Text> : <EventList label={t('nav.history')} events={events} onRestore={(event) => void restore(event)} />}
      </Section>
    </SidePanel>
  )
}
