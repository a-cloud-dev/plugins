import type { IssueRowView, ProjectWorkView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { Page } from '@/ui/Page'
import { Item, List } from '@/ui/List'
import { StatusChip } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { useProjectsT } from '../messages'
import { issueUrl, goTo } from '../model/nav'
import { openCreate } from '../state/create'
import { IssueKey, PriorityIcon } from './Glyphs'
import { ClockIcon, PlusIcon } from 'lucide-react'

function IssueGroup({ title, issues, empty }: { title: string; issues: IssueRowView[]; empty: string }) {
  return (
    <section className="grid gap-2">
      <h2 className="text-sm font-semibold">{title}</h2>
      {issues.length === 0 ? <p className="text-sm text-muted-foreground">{empty}</p> : (
        <List label={title}>
          {issues.map((issue) => (
            <Item key={issue.id} href={issueUrl(issue.projectKey, issue.key)} onClick={() => goTo(issueUrl(issue.projectKey, issue.key))}>
              <PriorityIcon value={issue.priority} />
              <span className="w-24 shrink-0"><IssueKey value={issue.key} resolved={issue.resolved} /></span>
              <span className={cn('min-w-0 flex-1 truncate', issue.resolved && 'text-muted-foreground line-through')}>{issue.summary}</span>
              {issue.dueDate ? <StatusChip label={issue.dueDate} outlined /> : null}
            </Item>
          ))}
        </List>
      )}
    </section>
  )
}

export function WorkView({ work }: { work: ProjectWorkView }) {
  const t = useProjectsT()
  const idle = work.assigned.length === 0 && work.recent.length === 0
  return (
    <Page title={t('prj.nav.work')} actions={<Button variant="filled" icon={PlusIcon} onClick={() => openCreate()}>{t('prj.issue.create')}</Button>}>
      {idle ? <Empty icon={ClockIcon} title={t('prj.work.empty')} body={t('prj.work.emptyBody')} /> : (
        <div className="grid gap-6">
          <IssueGroup title={t('prj.work.assigned')} issues={work.assigned} empty={t('prj.work.noneAssigned')} />
          {work.recent.length > 0 ? <IssueGroup title={t('prj.work.recent')} issues={work.recent} empty="" /> : null}
        </div>
      )}
    </Page>
  )
}
