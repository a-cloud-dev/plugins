import { AppHeader, Button, Callout, Empty, List, Menu, Section, useState, type Mark } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { FirstProject } from './first-project.tsx'
import { ListItem } from './fitting.tsx'
import { get, put } from './generated.ts'
import { filled } from './list-columns.ts'
import { HeadActions } from './head-actions.tsx'
import { IssueTable } from './issue-table.tsx'
import { dateOf, dateTime, isWritable, useText } from './model.ts'
import { Notices } from './notices.tsx'
import { Shell } from './shell.tsx'
import { useWalk } from './walk.ts'
import type { Frame, IssueRow, Names } from './types.ts'

type Waiting = { id: number; key: string; project: string; summary: string; author: string | null; text: string; at: number; mentioned: boolean }

type Approval = { id: number; name: string; projectKey: string; project: string; releaseDate: string | null; total: number; done: number }

type Work = { approvals: Approval[]; assigned: IssueRow[]; recent: IssueRow[]; due: IssueRow[]; waiting: Waiting[] }

const MOST_WAITING = 3
const SHOWN = ['priority', 'type', 'key', 'due', 'status']

const counted = (issues: IssueRow[]): Mark[] => (issues.length === 0 ? [] : [{ kind: 'text', text: String(issues.length), tone: 'muted' }])

function Answers({ waiting }: { waiting: Waiting[] }) {
  const t = useText()
  const [all, setAll] = useState(false)
  if (waiting.length === 0) return null
  const shown = all ? waiting : waiting.slice(0, MOST_WAITING)
  return (
    <Section title={t('prj.work.waiting')} {...(shown.length < waiting.length && { actions: [{ id: 'all', label: t('prj.work.all', { n: waiting.length }) }], onAction: () => setAll(true) })}>
      <List label={t('prj.work.waiting')}>
        {shown.map(({ id, key, project, summary, author, text, at, mentioned }) => {
          const name = author ?? t('prj.deletedUser')
          return <ListItem key={id} title={`${key} ${summary}`} description={t(mentioned ? 'prj.work.toYou' : 'prj.work.onYours', { name, text })} leading={[{ kind: 'avatar', name }]} meta={dateTime(at, t)} to={issueAddress(project, key)} />
        })}
      </List>
    </Section>
  )
}

function Approvals({ approvals }: { approvals: Approval[] }) {
  const t = useText()
  const { act, error } = useAct()
  if (approvals.length === 0) return null
  const decide = ({ id, projectKey }: Approval, state: string) => void act('put', put(`/${projectKey}/releases/${id}/approval`), { state, back: get('/') })
  return (
    <Section title={t('prj.work.approvals')} hint={t('prj.work.approvalsHint')}>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      <List label={t('prj.work.approvals')}>
        {approvals.map((asked) => {
          const { id, name, project, projectKey, releaseDate, total, done } = asked
          const progress = total === 0 ? t('prj.release.noIssues') : t('prj.release.progress', { done, total })
          const due = releaseDate === null ? [] : [t('prj.release.due', { date: dateOf(releaseDate, t) })]
          const decision = (state: string, icon: 'check' | 'close') => ({ id: state, icon, label: `${t(`prj.release.${state}`)}: ${name}` })
          return <ListItem key={id} title={name} description={[project, progress, ...due].join(' · ')} leading={[{ kind: 'icon', icon: 'rocket', label: t('prj.version.release') }]} to={get(`/${projectKey}/releases/${id}`)} actions={[decision('approved', 'check'), decision('declined', 'close')]} onAction={(state) => decide(asked, state)} />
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
  const choose = (id: string) => (id === 'notices' ? setChoosing(true) : void visit('put', put('/keys'), { on: !frame.keys, back: get('/') }))
  const isIdle = work.assigned.length + work.recent.length + work.waiting.length + work.approvals.length === 0
  const first = !frame.projects.some(isWritable)
  const dueIds = work.due.map((issue) => issue.id)
  const later = work.assigned.filter((issue) => !dueIds.includes(issue.id))
  useWalk([...new Set([...work.due, ...later, ...work.recent].map((issue) => issue.key))])
  return (
    <Shell frame={frame} title={t('prj.nav.work')} active="work" back={get('/')} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.work')}>
        <HeadActions>
          <Menu label={t('prj.more')} icon="more" items={[{ id: 'notices', label: t('prj.notices.choose') }, { id: 'keys', label: t('prj.keys'), checked: frame.keys }]} onChoose={choose} />
        </HeadActions>
      </AppHeader>
      {choosing ? <Notices frame={frame} onClose={() => setChoosing(false)} /> : null}
      {isIdle && first ? (
        <FirstProject onCreating={setCreating} />
      ) : isIdle ? (
        <Empty icon="inbox" title={t('prj.work.empty')} body={t('prj.work.emptyBody')}>
          <Button variant="filled" onPress={() => setCreating({})}>{t('prj.issue.create')}</Button>
        </Empty>
      ) : (
        <>
          <Approvals approvals={work.approvals} />
          <Answers waiting={work.waiting} />
          {work.due.length > 0 ? (
            <Section title={t('prj.work.due')} facts={counted(work.due)}>
              <IssueTable label={t('prj.work.due')} issues={work.due} names={names} columns={filled(SHOWN, work.due)} />
            </Section>
          ) : null}
          {later.length > 0 || work.due.length === 0 ? (
            <Section title={t('prj.work.assigned')} facts={counted(later)}>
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
