import { SidePanel } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import type { Child } from './create-issue.tsx'
import { get } from './generated.ts'
import { Issue } from './issue.tsx'
import type { PanelData, ProjectView } from './types.ts'

type PanelProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void }

export function Panel({ data, projects, back, closed, onSubtask }: PanelProps) {
  const visit = useTurn()
  return (
    <SidePanel label={data.detail.issue.key} onClose={() => void visit('get', get(closed as `/${string}/board`))}>
      <Issue data={data} projects={projects} back={back} closed={closed} onSubtask={onSubtask} />
    </SidePanel>
  )
}
