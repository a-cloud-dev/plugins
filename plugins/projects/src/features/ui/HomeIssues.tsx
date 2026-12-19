import type { HomeIssue } from '@/types/api'
import { Item, List } from '@/ui/List'
import { goTo, issueUrl } from '../model/nav'
import { IssueKey, PriorityIcon } from './Glyphs'

export function HomeIssues({ issues, title }: { issues: HomeIssue[]; title: string }) {
  return (
    <section aria-labelledby="home-issues" className="grid gap-2">
      <h2 id="home-issues" className="text-md font-semibold">{title}</h2>
      <List label={title}>
        {issues.map((issue) => (
          <Item key={issue.key} href={issueUrl(issue.projectKey, issue.key)} onClick={() => goTo(issueUrl(issue.projectKey, issue.key))}>
            <PriorityIcon value={issue.priority} />
            <span className="w-24 shrink-0"><IssueKey value={issue.key} /></span>
            <span className="min-w-0 flex-1 truncate">{issue.summary}</span>
            {issue.dueDate ? <span className="text-xs text-muted-foreground">{issue.dueDate}</span> : null}
          </Item>
        ))}
      </List>
    </section>
  )
}
