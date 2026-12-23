import { AppHeader, Button, Empty, List, ListItem, Section, useState } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { columnMarks, leading, second } from './list-columns.ts'
import { useText } from './model.ts'
import { Shell } from './shell.tsx'
import type { Frame, IssueRow, Names } from './types.ts'

const SHOWN = ['priority', 'type', 'key', 'due', 'status']

export function IssueLinks({ label, issues, names, empty, columns = SHOWN }: { label: string; issues: IssueRow[]; names: Names; empty?: string; columns?: string[] }) {
  const t = useText()
  return (
    <List label={label} empty={empty}>
      {issues.map((issue) => (
        <ListItem key={issue.id} title={issue.summary} struck={issue.resolved} leading={leading(issue, names, columns, t)} description={second(issue, names, columns, t)} trailing={columnMarks(issue, columns, t)} to={issueAddress(issue.projectKey, issue.key)} />
      ))}
    </List>
  )
}

export function YourWork({ frame, work, names }: { frame: Frame; work: { assigned: IssueRow[]; recent: IssueRow[] }; names: Names }) {
  const t = useText()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const isIdle = work.assigned.length === 0 && work.recent.length === 0
  return (
    <Shell frame={frame} title={t('prj.nav.work')} active="work" back={get('/')} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.work')} />
      {isIdle ? (
        <Empty icon="inbox" title={t('prj.work.empty')} body={t('prj.work.emptyBody')}>
          <Button variant="filled" onPress={() => setCreating({})}>{t('prj.issue.create')}</Button>
        </Empty>
      ) : (
        <>
          <Section title={t('prj.work.assigned')} hint={String(work.assigned.length)}>
            <IssueLinks label={t('prj.work.assigned')} issues={work.assigned} names={names} empty={t('prj.work.noneAssigned')} />
          </Section>
          {work.recent.length > 0 ? (
            <Section title={t('prj.work.recent')}>
              <IssueLinks label={t('prj.work.recent')} issues={work.recent} names={names} columns={[...SHOWN, 'assignee']} />
            </Section>
          ) : null}
        </>
      )}
    </Shell>
  )
}
