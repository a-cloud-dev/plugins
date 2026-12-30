import { AppHeader, Button, Empty, List, Spacer, Tabs, useState, useT, useVisit } from '@a-cloud/ui'
import { addressOf } from '../shared/filter.ts'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { SpaceRow } from '../shared/SpaceRow.tsx'
import { hasPersonal, type FrameData, type Space } from '../shared/types.ts'

export type SpacesData = { frame: FrameData; query: string; archived: boolean; found: Space[] }

export function Spaces({ frame, query, archived, found }: SpacesData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [creating, setCreating] = useState(false)
  const isFresh = query === ''
  const find = (text: string) => void visit('get', addressOf('/spaces', { q: text, archived: String(archived) }), undefined, { only: ['found', 'query'], background: true })
  return (
    <Frame title={t('nav.spaces')} frame={frame} at="spaces" act={act} finder={{ value: query, placeholder: t('spaces.filter'), onType: find }}>
      <AppHeader title={t('nav.spaces')}>
        <Tabs
          label={t('nav.spaces')}
          active={archived ? 'archived' : 'all'}
          items={[
            { id: 'all', label: t('spaces.all'), to: '/spaces' },
            { id: 'archived', label: t('spaces.archived'), to: '/spaces?archived=true' },
          ]}
        />
        <Spacer />
        <Button onPress={() => setCreating(true)}>{t('space.new')}</Button>
      </AppHeader>
      {found.length === 0 ? (
        <Empty icon="folder" title={t(archived ? 'spaces.archived.empty' : isFresh ? 'home.empty' : 'spaces.empty')} body={archived ? undefined : t(isFresh ? 'home.empty.body' : 'spaces.empty.body')} />
      ) : (
        <List label={t('nav.spaces')}>
          {found.map((space) => (
            <SpaceRow key={space.id} space={space} act={act} />
          ))}
        </List>
      )}
      {creating ? <NewSpace personal={hasPersonal(frame.spaces)} onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
