import { useState } from '@a-cloud/ui'
import { Issue } from './issue.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { Shell } from './shell.tsx'
import type { Frame, PanelData, ProjectView } from './types.ts'

type IssueViewProps = { frame: Frame; project: ProjectView; panel: PanelData; packed?: boolean }

export function ProjectIssue({ frame, project, panel, packed = false }: IssueViewProps) {
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const key = panel.detail.issue.key
  const back = get(`/${project.key}/issues/${key}`)
  return (
    <Shell frame={frame} title={`${key} ${panel.detail.issue.summary}`.slice(0, 500)} active="issue" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="issues" back={back} />
      <Issue key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={`/${project.key}/board`} onSubtask={setCreating} packed={packed} full />
    </Shell>
  )
}
