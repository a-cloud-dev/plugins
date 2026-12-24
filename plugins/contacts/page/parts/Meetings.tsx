import { List, ListItem, Section, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { day, moment } from '../shared/format.ts'
import type { Meetings as Found } from '../shared/types.ts'

const NONE: Found = { coming: [], past: [] }

export function Meetings({ id, act }: { id: number; act: Act }) {
  const t = useT()
  const [found, setFound] = useState<Found>(NONE)
  useEffect(() => {
    void act.ask<Found>(`/c/${id}/meetings`, NONE, true).then(setFound)
  }, [id])
  const parts = (['coming', 'past'] as const).filter((part) => found[part].length > 0)
  return (
    <>
      {parts.map((part) => (
        <Section key={part} title={t(`meetings.${part}`)}>
          <List label={t(`meetings.${part}`)}>
            {found[part].map(({ uid, title, place, at, whole_day }) => (
              <ListItem key={uid} title={title.slice(0, 200) || t('meetings.untitled')} description={place.slice(0, 200) || undefined} meta={whole_day ? day(t, at) : moment(t, at)} />
            ))}
          </List>
        </Section>
      ))}
    </>
  )
}
