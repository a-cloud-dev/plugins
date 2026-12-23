import { AppHeader, Button, Empty, IconButton, List, ListItem, Row, Section, Stack, useState, useT } from '@a-cloud/ui'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { fill, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { SpaceRow } from '../shared/SpaceRow.tsx'
import { reaches, type FrameData, type Recent, type Space } from '../shared/types.ts'

const A_FEW = 5

export type HomeData = { frame: FrameData; visited: Recent[]; starred: Recent[]; updated: Recent[]; drafts: Recent[] }

function NextSteps({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  return (
    <Section title={t('next')}>
      <List label={t('next')}>
        <ListItem title={t('next.write')} description={t('next.write.body')} leading={[{ kind: 'icon', icon: 'edit', label: t('page') }]} onPress={() => void act.run('post', '/pages', { space: space.id, parent: null, title: '', template: '' })} />
        {space.home === null ? null : <ListItem title={fill(t('next.home'), { space: space.name })} description={t('next.home.body')} leading={[{ kind: 'icon', icon: 'note', label: t('page') }]} to={`/pages/${space.home}/edit`} />}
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
            description={page.editor && !edit ? `${page.space} · ${page.editor}` : page.space}
            meta={when(t, page.at)}
            leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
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
  const hasPersonal = frame.spaces.some((space) => space.personal && space.role === 'admin')
  const personal = <Button onPress={() => void act.run('post', '/personal')}>{t('space.personal.create')}</Button>
  const create = <Button onPress={() => setCreating(true)}>{t('space.new')}</Button>
  return (
    <Frame title={t('home.title')} frame={frame} at="overview" act={act}>
      <AppHeader title={t('home.title')}>{frame.spaces.length === 0 ? null : <IconButton icon="plus" label={t('space.new')} onPress={() => setCreating(true)} />}</AppHeader>
      {frame.spaces.length === 0 ? (
        <Empty icon="note" title={t('home.empty')} body={t('home.empty.body')}>
          {create}
          {personal}
        </Empty>
      ) : (
        <Stack gap={6}>
          {begun && first ? <NextSteps space={first} act={act} /> : null}
          <Pages title={t('home.drafts')} pages={drafts} edit />
          <Pages title={t('home.updated')} pages={updated} />
          <Pages title={t('home.visited')} pages={visited} />
          <Pages title={t('home.starred')} pages={starred} />
          <Section title={t('home.spaces')}>
            <List label={t('home.spaces')}>
              {frame.spaces.slice(0, 12).map((space) => (
                <SpaceRow key={space.id} space={space} act={act} />
              ))}
            </List>
            {hasPersonal ? null : <Row>{personal}</Row>}
          </Section>
        </Stack>
      )}
      {creating ? <NewSpace onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
