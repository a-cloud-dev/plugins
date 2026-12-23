import { Button, List, ListColumn, ListItem, Section, useT, type Mark } from '@a-cloud/ui'
import type { Frame } from '../generated.ts'
import type { Act } from './act.ts'
import { shortOf } from './clock.ts'
import { railOf, type RailRow } from './rail.ts'
import { pathOf } from './rooms.ts'

const MOST_ROWS = 60

const SIGNS: Record<string, 'people' | 'calendar'> = { group: 'people', meeting: 'calendar' }

export function Column({ frame, act }: { frame: Frame; act: Act }) {
  const t = useT()
  const { groups } = railOf(frame, 'chat', t('you.said'))
  const faceOf = (row: RailRow): Mark => {
    const icon = SIGNS[row.kind]
    return icon ? { kind: 'icon', icon, label: t('search.chat') } : { kind: 'avatar', name: row.name, size: 'medium' }
  }
  let left = MOST_ROWS
  const shown = groups.map((group) => {
    const rows = group.rows.slice(0, left)
    left -= rows.length
    return { ...group, rows }
  })
  return (
    <ListColumn label={t('nav.chat')} open onBack={() => act.go('/')}>
      {shown.filter((group) => group.rows.length > 0).map((group) => (
        <Section key={group.id} title={group.title || t(`rail.${group.id}`)}>
          <List label={group.title || t(`rail.${group.id}`)}>
            {group.rows.map((row) => (
              <ListItem
                key={row.id}
                title={row.name.trim() || t('room.nameless')}
                description={row.invited ? t('nav.invited') : row.words || undefined}
                meta={row.at ? shortOf(row.at, t('locale')) : undefined}
                leading={[faceOf(row)]}
                strong={row.unread > 0 || row.invited}
                to={pathOf(row.id)}
              />
            ))}
          </List>
        </Section>
      ))}
      {left > 0 ? null : <Button onPress={() => act.go('/')}>{t('rail.all')}</Button>}
    </ListColumn>
  )
}
