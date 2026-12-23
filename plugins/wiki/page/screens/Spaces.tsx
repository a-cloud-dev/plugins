import { AppHeader, Button, Empty, List, Row, SearchField, Spacer, Tabs, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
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
  const [typed, setTyped] = useState(query)
  const [creating, setCreating] = useState(false)
  const shown = useRef(query)
  useEffect(() => {
    if (typed === shown.current) return
    const timer = setTimeout(() => {
      shown.current = typed
      void visit('get', `/spaces?q=${encodeURIComponent(typed)}&archived=${archived}`, undefined, { only: ['found', 'query'], background: true })
    }, 200)
    return () => clearTimeout(timer)
  }, [typed])
  return (
    <Frame title={t('nav.spaces')} frame={frame} at="spaces" act={act}>
      <AppHeader title={t('nav.spaces')}>
        <Tabs
          label={t('nav.spaces')}
          active={archived ? 'archived' : 'all'}
          items={[
            { id: 'all', label: t('spaces.all'), to: '/spaces' },
            { id: 'archived', label: t('spaces.archived'), to: '/spaces?archived=true' },
          ]}
        />
      </AppHeader>
      <Row gap={2}>
        <SearchField label={t('spaces.filter')} placeholder={t('spaces.filter')} value={typed} onChange={setTyped} />
        <Spacer />
        <Button onPress={() => setCreating(true)}>{t('space.new')}</Button>
      </Row>
      {found.length === 0 ? (
        <Empty icon="folder" title={t(archived ? 'spaces.archived.empty' : 'spaces.empty')} body={archived ? undefined : t('spaces.empty.body')} />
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
