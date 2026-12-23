import { AppHeader, Button, Empty, IconButton, List, ListItem, Menu, Section, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, put } from './generated.ts'
import { filled } from './list-columns.ts'
import { IssueTable } from './issue-table.tsx'
import { dateTime, isWritable, useText } from './model.ts'
import { Notices } from './notices.tsx'
import { Shell } from './shell.tsx'
import { useWalk } from './walk.ts'
import type { Frame, IssueRow, Names } from './types.ts'

type Waiting = { id: number; key: string; project: string; summary: string; author: string | null; text: string; at: number; mentioned: boolean }

type Work = { assigned: IssueRow[]; recent: IssueRow[]; due: IssueRow[]; waiting: Waiting[] }

const SHOWN = ['priority', 'type', 'key', 'due', 'status']

function Answers({ waiting }: { waiting: Waiting[] }) {
  const t = useText()
  if (waiting.length === 0) return null
  return (
    <Section title={t('prj.work.waiting')}>
      <List label={t('prj.work.waiting')}>
        {waiting.map(({ id, key, project, summary, author, text, at, mentioned }) => {
          const name = author ?? t('prj.deletedUser')
          return <ListItem key={id} title={`${key} ${summary}`} description={t(mentioned ? 'prj.work.toYou' : 'prj.work.onYours', { name, text })} leading={[{ kind: 'avatar', name }]} meta={dateTime(at, t)} to={issueAddress(project, key)} />
        })}
      </List>
    </Section>
  )
}

export function YourWork({ frame, work, names }: { frame: Frame; work: Work; names: Names }) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [choosing, setChoosing] = useState(false)
  const isIdle = work.assigned.length + work.recent.length + work.waiting.length === 0
  const first = !frame.projects.some(isWritable)
  const dueIds = work.due.map((issue) => issue.id)
  const later = work.assigned.filter((issue) => !dueIds.includes(issue.id))
  useWalk([...new Set([...work.due, ...later, ...work.recent].map((issue) => issue.key))])
  return (
    <Shell frame={frame} title={t('prj.nav.work')} active="work" back={get('/')} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.work')}>
        <IconButton icon="bell" label={t('prj.notices.title')} onPress={() => setChoosing(true)} />
        <Menu label={t('prj.more')} icon="more" items={[{ id: 'keys', label: t('prj.keys'), checked: frame.keys }]} onChoose={() => void visit('put', put('/keys'), { on: !frame.keys, back: get('/') })} />
      </AppHeader>
      {choosing ? <Notices frame={frame} onClose={() => setChoosing(false)} /> : null}
      {isIdle ? (
        <Empty icon="inbox" title={t(first ? 'prj.directory.empty' : 'prj.work.empty')} body={t(first ? 'prj.directory.emptyBody' : 'prj.work.emptyBody')}>
          <Button variant="filled" onPress={() => setCreating({})}>{t(first ? 'prj.project.create' : 'prj.issue.create')}</Button>
          {first ? <Button variant="outlined" onPress={() => setCreating({ examples: true })}>{t('prj.project.examples')}</Button> : null}
        </Empty>
      ) : (
        <>
          <Answers waiting={work.waiting} />
          {work.due.length > 0 ? (
            <Section title={t('prj.work.due')} hint={String(work.due.length)}>
              <IssueTable label={t('prj.work.due')} issues={work.due} names={names} columns={filled(SHOWN, work.due)} />
            </Section>
          ) : null}
          {later.length > 0 || work.due.length === 0 ? (
            <Section title={t('prj.work.assigned')} hint={String(later.length)}>
              <IssueTable label={t('prj.work.assigned')} issues={later} names={names} columns={filled(SHOWN, later)} empty={t('prj.work.noneAssigned')} />
            </Section>
          ) : null}
          {work.recent.length > 0 ? (
            <Section title={t('prj.work.recent')}>
              <IssueTable label={t('prj.work.recent')} issues={work.recent} names={names} columns={filled([...SHOWN, 'assignee'], work.recent)} />
            </Section>
          ) : null}
        </>
      )}
    </Shell>
  )
}
