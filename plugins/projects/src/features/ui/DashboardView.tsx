import { useState } from 'react'
import type { GadgetDataView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { Page } from '@/ui/Page'
import { Item, List } from '@/ui/List'
import { Section } from '@/ui/Section'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'
import { goTo, issueUrl } from '../model/nav'
import { GadgetDialog } from './GadgetDialog'
import { IssueKey, PriorityIcon } from './Glyphs'
import { LayoutDashboardIcon, PlusIcon, XIcon } from 'lucide-react'

function Gadget({ data }: { data: GadgetDataView }) {
  const t = useProjectsT()
  const peak = Math.max(1, ...data.buckets.map((bucket) => bucket.count))
  const remove = <IconButton small icon={XIcon} label={t('prj.dashboard.remove')} onClick={() => void act(() => projectsApi.deleteGadget(data.gadget.id), 'gadgets')} />
  const label = (text: string) => (data.gadget.groupBy === 'priority' ? t.by(`prj.priority.${['', 'lowest', 'low', 'medium', 'high', 'highest'][Number(text)] ?? 'medium'}`) : text || t('prj.unassigned'))
  return (
    <Section framed title={`${data.gadget.title} (${data.total})`} hint={data.gadget.query || undefined} actions={remove}>
      {data.error ? <p role="alert" className="text-sm text-destructive">{data.error}</p> : null}
      {data.gadget.kind === 'list' ? (
        data.issues.length === 0 && !data.error ? <p className="text-sm text-muted-foreground">{t('prj.dashboard.none')}</p> : (
          <List label={data.gadget.title}>
            {data.issues.map((issue) => (
              <Item key={issue.id} href={issueUrl(issue.projectKey, issue.key)} onClick={() => goTo(issueUrl(issue.projectKey, issue.key))}>
                <PriorityIcon value={issue.priority} />
                <span className="w-24 shrink-0"><IssueKey value={issue.key} resolved={issue.resolved} /></span>
                <span className="min-w-0 flex-1 truncate">{issue.summary}</span>
              </Item>
            ))}
          </List>
        )
      ) : (
        <ul className="grid gap-2">
          {data.buckets.map((bucket) => (
            <li key={bucket.label} className="flex items-center gap-2 text-sm">
              <span className="w-32 shrink-0 truncate text-muted-foreground">{label(bucket.label)}</span>
              <span className="h-2 flex-1 rounded-sm bg-muted"><span className="block h-2 rounded-sm bg-primary" style={{ width: `${(bucket.count / peak) * 100}%` }} /></span>
              <span className="w-8 text-right tabular-nums">{bucket.count}</span>
            </li>
          ))}
        </ul>
      )}
    </Section>
  )
}

export function DashboardView({ gadgets }: { gadgets: GadgetDataView[] }) {
  const t = useProjectsT()
  const [adding, setAdding] = useState(false)
  const add = <Button variant="filled" icon={PlusIcon} onClick={() => setAdding(true)}>{t('prj.dashboard.add')}</Button>
  return (
    <Page title={t('prj.nav.dashboard')} actions={add}>
      {gadgets.length === 0 ? <Empty icon={LayoutDashboardIcon} title={t('prj.dashboard.empty')} body={t('prj.dashboard.emptyBody')} action={add} /> : (
        <div className="grid items-start gap-4 lg:grid-cols-2">
          {gadgets.map((data) => <Gadget key={data.gadget.id} data={data} />)}
        </div>
      )}
      {adding ? <GadgetDialog onClose={() => setAdding(false)} /> : null}
    </Page>
  )
}
