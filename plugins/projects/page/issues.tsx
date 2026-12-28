import { Button, Empty, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { useAsking } from './asking.ts'
import { BulkBar } from './bulk-bar.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { ProjectHeader } from './header.tsx'
import { ImportDialog } from './import-dialog.tsx'
import { IssueList } from './issue-list.tsx'
import { ROLE, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { Shell } from './shell.tsx'
import type { Config, Found, Frame, PanelData, Person, ProjectView } from './types.ts'

type ProjectIssuesProps = { frame: Frame; project: ProjectView; config: Config; people: Person[]; found: Found; panel?: PanelData | null }

export function ProjectIssues({ frame, project, config, people, found, panel }: ProjectIssuesProps) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [importing, setImporting] = useState(false)
  const path = `/${project.key}/issues`
  const { q, offset, kept: keep } = found
  const asking = useAsking({ path, found, project: project.key, config })
  const selected = panel?.detail.issue.key
  const closed = listAddress(path, { q, offset, keep })
  const back = listAddress(path, { q, offset, keep, issue: selected })
  const kinds = config.types.filter((type) => asking.read.chosen.type.includes(type.name))
  const kind = kinds.length === 1 ? String(kinds[0]!.id) : undefined
  const canEdit = project.role >= ROLE.member && !project.archived
  return (
    <Shell frame={frame} title={project.name} active="issues" back={back} current={project} finding={asking.finding} kind={kind} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="issues" back={back} />
      <IssueList
        {...{ path, found, canEdit, selected, asking }}
        editing={{ mayEdit: (issue) => canEdit && !issue.archived, peopleOf: () => people, config }}
        label={t('prj.tab.issues')}
        names={config}
        filters={frame.filters}
        project={project.key}
        onImport={canEdit ? () => setImporting(true) : undefined}
        bulk={(chosen) => <BulkBar {...chosen} project={project} projects={frame.projects} config={config} people={people} />}
        empty={
          <Empty icon={q === '' ? 'task' : 'search'} title={t(q === '' ? 'prj.list.none' : 'prj.list.empty')} body={t(q === '' ? 'prj.list.noneBody' : 'prj.list.emptyBody')}>
            {canEdit ? <Button variant="filled" onPress={() => setCreating({ kind })}>{t('prj.issue.create')}</Button> : null}
          </Empty>
        }
      />
      {importing ? <ImportDialog projectKey={project.key} people={people} mayAdd={project.role >= ROLE.admin} onClose={(changed) => { setImporting(false); if (changed) void visit('get', closed) }} /> : null}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={closed} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
