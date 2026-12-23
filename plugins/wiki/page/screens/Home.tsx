import { AppHeader, Button, Empty, IconButton, List, ListItem, Section, Stack, useState, useT } from '@a-cloud/ui'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { SpaceRow } from '../shared/SpaceRow.tsx'
import { hasPersonal, reaches, type FrameData, type Recent, type Space } from '../shared/types.ts'

const A_FEW = 5

export type HomeData = { frame: FrameData; visited: Recent[]; starred: Recent[]; updated: Recent[]; drafts: Recent[] }

function NextSteps({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  return (
    <Section title={t('next')}>
      <List label={t('next')}>
        <ListItem title={t('next.write')} description={t('next.write.body')} leading={[{ kind: 'icon', icon: 'edit', label: t('page') }]} onPress={() => void act.run('post', '/pages', { space: space.id, parent: null, title: '', template: '' })} />
        {reaches(space.role, 'admin') && !space.personal ? <ListItem title={t('next.people')} description={t('next.people.body')} leading={[{ kind: 'icon', icon: 'people', label: t('people.group') }]} to={`/spaces/${space.key}/settings`} /> : null}
      </List>
    </Section>
  )
}

function Pages({ title, pages, edit = false }: { title: string; pages: Recent[]; edit?: boolean }) {
  const t = useT()
  if (pages.length === 0) return null
  return (
    <Section title={title}>
      <List label={title}>
        {pages.map((page) => (
          <ListItem
            key={page.id}
            title={page.title || t('untitled')}
            description={[page.space, edit ? '' : page.editor, page.summary].filter(Boolean).join(' · ')}
            meta={when(t, page.at)}
            leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
            trailing={page.fresh ? [{ kind: 'chip', label: t(page.news_since === null ? 'home.fresh' : 'home.changed'), signal: 'blue' }] : undefined}
            to={edit ? `/pages/${page.id}/edit` : `/pages/${page.id}`}
          />
        ))}
      </List>
    </Section>
  )
}

export function Home({ frame, visited, starred, updated, drafts }: HomeData) {
  const t = useT()
  const act = useAct()
  const [creating, setCreating] = useState(false)
  const first = frame.spaces.find((space) => reaches(space.role, 'edit'))
  const begun = updated.length === 0 && visited.length < A_FEW
  const side = drafts.length + visited.length + starred.length > 0
  const create = <Button onPress={() => setCreating(true)}>{t('space.new')}</Button>
  return (
    <Frame title={t('home.title')} frame={frame} at="overview" act={act}>
      <AppHeader title={t('home.title')}>{frame.spaces.length === 0 ? null : <IconButton icon="plus" label={t('space.new')} onPress={() => setCreating(true)} />}</AppHeader>
      {frame.spaces.length === 0 ? (
        <Empty icon="note" title={t('home.empty')} body={t('home.empty.body')}>
          {create}
        </Empty>
      ) : (
        <Stack gap={6} aside={side}>
          <Stack gap={6}>
            {begun && first ? <NextSteps space={first} act={act} /> : null}
            <Pages title={t('home.updated')} pages={updated} />
            <Section title={t('home.spaces')}>
              <List label={t('home.spaces')}>
                {frame.spaces.slice(0, 12).map((space) => (
                  <SpaceRow key={space.id} space={space} act={act} />
                ))}
              </List>
            </Section>
          </Stack>
          {side ? (
            <Stack gap={6}>
              <Pages title={t('home.drafts')} pages={drafts} edit />
              <Pages title={t('home.visited')} pages={visited} />
              <Pages title={t('home.starred')} pages={starred} />
            </Stack>
          ) : null}
        </Stack>
      )}
      {creating ? <NewSpace personal={hasPersonal(frame.spaces)} onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
