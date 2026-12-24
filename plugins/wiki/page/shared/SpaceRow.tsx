import { ListItem, useT, type Mark } from '@a-cloud/ui'
import type { Act } from './act.ts'
import type { Space } from './types.ts'

const markOf = (space: Space): Mark => (space.emoji === '' ? { kind: 'avatar', name: space.name, square: true, colour: space.colour } : { kind: 'text', text: space.emoji })

export const ShortRow = ({ space }: { space: Space }) => <ListItem title={space.name} description={space.description || undefined} to={`/spaces/${space.key}`} leading={[markOf(space)]} />

export function SpaceRow({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  const toggle = (mark: string) => {
    const on = mark === 'star' ? !space.starred : !space.watching
    void act.run('put', `/spaces/${space.key}/marks/${mark}`, { on })
  }
  return (
    <ListItem
      title={space.name}
      oneLine
      description={space.description || space.key}
      to={`/spaces/${space.key}`}
      leading={[markOf(space)]}
      trailing={[{ kind: 'text', text: space.personal ? t('space.personal') : t(`role.${space.role}`), tone: 'muted', hideOnNarrow: true }]}
      actions={[
        { id: 'star', icon: 'star', label: t(space.starred ? 'space.unstar' : 'space.star'), pressed: space.starred },
        { id: 'watch', icon: 'bell', label: t(space.watching ? 'space.unwatch' : 'space.watch'), pressed: space.watching },
      ]}
      onAction={toggle}
    />
  )
}
