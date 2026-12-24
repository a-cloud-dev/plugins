import { Button, List, ListColumn, ListItem, Section, useT, type Mark } from '@a-cloud/ui'
import type { Frame } from '../generated.ts'
import type { Act } from './act.ts'
import { shortOf } from './clock.ts'
import { railOf, type RailRow } from './rail.ts'
import { pathOf } from './rooms.ts'

const MOST_ROWS = 60

const SIGNS: Record<string, 'people' | 'calendar' | 'comment'> = { group: 'people', meeting: 'calendar', channel: 'comment' }

export function Column({ frame, act, area }: { frame: Frame; act: Act; area: 'chat' | 'teams' }) {
  const t = useT()
  const { groups } = railOf(frame, area, t('you.said'))
  const faceOf = (row: RailRow): Mark => {
    const icon = SIGNS[row.kind]
    return icon ? { kind: 'icon', icon, label: t(row.kind === 'channel' ? 'search.channel' : 'search.chat') } : { kind: 'avatar', name: row.name, size: 'medium' }
  }
  let left = MOST_ROWS
  const shown = groups.map((group) => {
    const rows = group.rows.slice(0, left)
    left -= rows.length
    return { ...group, rows }
  })
  return (
    <ListColumn label={t(`nav.${area}`)} open onBack={() => act.go(area === 'teams' ? '/teams' : '/')}>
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
