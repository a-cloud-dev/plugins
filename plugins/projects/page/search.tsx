import { AppHeader, Empty, useRef, useState } from '@a-cloud/ui'
import { listAddress } from './address.ts'
import { useAsking } from './asking.ts'
import { BulkAcross } from './bulk-across.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { FirstProject } from './first-project.tsx'
import { IssueList } from './issue-list.tsx'
import { isWritable, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { Shell } from './shell.tsx'
import type { Found, Frame, IssueRow, Names, PanelData } from './types.ts'

export function Search({ frame, names, found, panel }: { frame: Frame; names: Names; found: Found; panel?: PanelData | null }) {
  const t = useText()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const { q, offset } = found
  const seen = useRef(new Map<number, IssueRow>())
  for (const issue of found.page.issues) seen.current.set(issue.id, issue)
  const asking = useAsking({ path: '/search', found })
  const selected = panel?.detail.issue.key
  const back = listAddress('/search', { q, offset, issue: selected })
  const saved = frame.filters.find((filter) => filter.query === q)
  return (
    <Shell frame={frame} title={saved?.name ?? t('prj.nav.search')} active={saved ? `filter${saved.id}` : 'search'} back={back} finding={asking.finding} creating={creating} onCreating={setCreating}>
      <AppHeader title={saved?.name ?? t('prj.nav.search')} />
      <IssueList
        {...{ found, names, selected, asking }}
        path="/search"
        label={t('prj.nav.search')}
        filters={frame.filters}
        canEdit={frame.projects.some(isWritable)}
        bulk={(chosen) => <BulkAcross {...chosen} frame={frame} names={names} issues={[...seen.current.values()]} />}
        empty={frame.projects.length === 0 ? <FirstProject onCreating={setCreating} /> : <Empty icon="search" title={t('prj.list.empty')} body={t('prj.list.emptyBody')} />}
      />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={listAddress('/search', { q, offset })} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
