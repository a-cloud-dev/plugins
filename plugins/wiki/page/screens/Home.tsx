import { AppHeader, Button, Empty, IconButton, List, ListItem, Section, Stack, useState, useT } from '@a-cloud/ui'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { named, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { ShortRow } from '../shared/SpaceRow.tsx'
import { TaskItem } from '../shared/TaskItem.tsx'
import { hasPersonal, reaches, type FrameData, type Recent, type Space, type TaskRow } from '../shared/types.ts'

export type HomeData = { frame: FrameData; tasks: TaskRow[]; visited: Recent[]; starred: Recent[]; news: Recent[]; drafts: Recent[]; begun: boolean }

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

function MyTasks({ tasks, act }: { tasks: TaskRow[]; act: Act }) {
  const t = useT()
  if (tasks.length === 0) return null
  return (
    <Section title={t('home.tasks')}>
      <List label={t('home.tasks')}>
        {tasks.slice(0, 5).map((task) => (
          <TaskItem key={task.id} task={task} act={act} />
        ))}
        {tasks.length > 5 ? <ListItem title={t('home.allTasks')} to="/tasks" /> : null}
      </List>
    </Section>
  )
}

function News({ pages }: { pages: Recent[] }) {
  const t = useT()
  if (pages.length === 0) return null
  return (
    <Section title={t('home.news')}>
      <List label={t('home.news')}>
        {pages.map((page) => (
          <ListItem
            key={page.id}
            title={named(page.emoji, page.title || t('untitled'))}
            description={[page.editor, page.space, page.summary].filter(Boolean).join(' · ')}
            meta={when(t, page.at)}
            leading={[{ kind: 'avatar', name: page.editor ?? '' }]}
            trailing={[{ kind: 'chip', label: t(page.seen === null ? 'home.fresh' : 'home.changed'), signal: page.seen === null ? 'green' : 'blue' }]}
            to={page.seen === null ? `/pages/${page.id}` : `/pages/${page.id}/history?from=${page.seen}&to=${page.version}`}
          />
        ))}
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
            description={page.space}
            meta={when(t, page.at)}
            leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
            to={edit ? `/pages/${page.id}/edit` : `/pages/${page.id}`}
          />
        ))}
      </List>
    </Section>
  )
}

function LeftOff({ pages }: { pages: Recent[] }) {
  const t = useT()
  if (pages.length === 0) return null
  return (
    <Section title={t('home.visited')}>
      <Stack columns={3} gap={3}>
        {pages.map((page) => (
          <List key={page.id} label={page.title || t('untitled')}>
            <ListItem
              title={page.title || t('untitled')}
              description={`${page.space} · ${when(t, page.at)}`}
              leading={[page.emoji === '' ? { kind: 'icon', icon: 'note', label: t('page') } : { kind: 'text', text: page.emoji }]}
              to={`/pages/${page.id}`}
            />
          </List>
        ))}
      </Stack>
    </Section>
  )
}

export function Home({ frame, tasks, visited, starred, news, drafts, begun }: HomeData) {
  const t = useT()
  const act = useAct()
  const [creating, setCreating] = useState(false)
  const first = frame.spaces.find((space) => reaches(space.role, 'edit'))
  const create = <Button onPress={() => setCreating(true)}>{t('space.new')}</Button>
  return (
    <Frame title={t('home.title')} frame={frame} at="overview" act={act}>
      <AppHeader title={t('home.title')}>{frame.spaces.length === 0 ? null : <IconButton icon="plus" label={t('space.new')} onPress={() => setCreating(true)} />}</AppHeader>
      {frame.spaces.length === 0 ? (
        <Empty icon="note" title={t('home.empty')} body={t('home.empty.body')}>
          {create}
        </Empty>
      ) : (
        <Stack gap={6} aside>
          <Stack gap={6}>
            {!begun && first ? <NextSteps space={first} act={act} /> : null}
            <LeftOff pages={visited} />
            <MyTasks tasks={tasks} act={act} />
            <News pages={news} />
            <Pages title={t('home.drafts')} pages={drafts} edit />
          </Stack>
          <Stack gap={6}>
            <Section title={t('home.spaces')}>
              <List label={t('home.spaces')}>
                {frame.spaces.slice(0, 8).map((space) => (
                  <ShortRow key={space.id} space={space} />
                ))}
              </List>
              {frame.spaces.length > 8 ? <List><ListItem title={t('home.allSpaces')} to="/spaces" /></List> : null}
            </Section>
            <Pages title={t('home.starred')} pages={starred} />
          </Stack>
        </Stack>
      )}
      {creating ? <NewSpace personal={hasPersonal(frame.spaces)} onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
