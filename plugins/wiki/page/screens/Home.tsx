import { AppHeader, Button, Empty, List, ListItem, Menu, Section, Stack, useState, useT } from '@a-cloud/ui'
import { NewSpace } from '../dialogs/NewSpace.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { Feed } from '../page/Feed.tsx'
import { PageRows } from '../shared/PageRows.tsx'
import { ShortRow } from '../shared/SpaceRow.tsx'
import { TaskItem } from '../shared/TaskItem.tsx'
import { hasPersonal, reaches, type FrameData, type Person, type Recent, type Space, type TaskRow } from '../shared/types.ts'

export type HomeData = { frame: FrameData; tasks: TaskRow[]; visited: Recent[]; starred: Recent[]; show: string; feed: Recent[]; followed: Person[]; me: string; daily: boolean; drafts: Recent[]; begun: boolean }

function NextSteps({ space, act }: { space: Space; act: Act }) {
  const t = useT()
  return (
    <Section title={t('next')}>
      <List label={t('next')}>
        <ListItem title={t('next.write')} description={t('next.write.body')} leading={[{ kind: 'icon', icon: 'edit', label: t('page') }]} onPress={() => void act.run('post', '/pages', { space: space.id, parent: null, title: '', template: '' })} />
        {reaches(space.role, 'admin') && !space.personal ? <ListItem title={t('next.people')} description={t('next.people.body')} leading={[{ kind: 'icon', icon: 'people', label: t('people.group') }]} to={`/spaces/${space.key}/settings?part=access`} /> : null}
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

const SHORT = { drafts: 8, starred: 8, visited: 5 }
const TIMES = { drafts: 'beside', starred: 'none', visited: 'below' } as const

function Pages({ kind, pages }: { kind: keyof typeof SHORT; pages: Recent[] }) {
  const t = useT()
  if (pages.length === 0) return null
  const rest = pages.length > SHORT[kind] ? { label: t(`home.all.${kind}`), to: `/mine?show=${kind}` } : undefined
  return (
    <Section title={t(`home.${kind}`)}>
      <PageRows label={t(`home.${kind}`)} pages={pages.slice(0, SHORT[kind])} edit={kind === 'drafts'} time={TIMES[kind]} rest={rest} />
    </Section>
  )
}

export function Home({ frame, tasks, visited, starred, show, feed, followed, me, daily, drafts, begun }: HomeData) {
  const t = useT()
  const act = useAct()
  const [creating, setCreating] = useState(false)
  const first = frame.spaces.find((space) => reaches(space.role, 'edit'))
  const tellDaily = () => void act.run('put', '/daily', { on: !daily }, { done: t(daily ? 'daily.off' : 'daily.on') })
  return (
    <Frame title={t('home.title')} frame={frame} at="overview" act={act}>
      <AppHeader title={t('home.title')}>
        {frame.spaces.length === 0 ? null : <Menu label={t('home.menu')} icon="more" items={[{ id: 'daily', label: t('daily'), icon: 'bell', checked: daily }]} onChoose={tellDaily} />}
      </AppHeader>
      {frame.spaces.length === 0 ? (
        <Empty icon="note" title={t('home.empty')} body={t('home.empty.body')}>
          <Button variant="filled" onPress={() => setCreating(true)}>{t('space.new')}</Button>
        </Empty>
      ) : (
        <Stack gap={6} aside>
          <Stack gap={6}>
            {!begun && first ? <NextSteps space={first} act={act} /> : null}
            <Feed show={show} pages={feed} followed={followed} me={me} act={act} />
            <MyTasks tasks={tasks} act={act} />
            <Pages kind="drafts" pages={drafts} />
          </Stack>
          <Stack gap={6}>
            <Pages kind="visited" pages={visited} />
            <Section title={t('home.spaces')} actions={[{ id: 'new', label: t('space.new') }]} onAction={() => setCreating(true)}>
              <List label={t('home.spaces')}>
                {frame.spaces.slice(0, 8).map((space) => (
                  <ShortRow key={space.id} space={space} />
                ))}
              </List>
              {frame.spaces.length > 8 ? <List><ListItem title={t('home.allSpaces')} to="/spaces" /></List> : null}
            </Section>
            <Pages kind="starred" pages={starred} />
          </Stack>
        </Stack>
      )}
      {creating ? <NewSpace personal={hasPersonal(frame.spaces)} onClose={() => setCreating(false)} /> : null}
    </Frame>
  )
}
