import { SidePanel } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import type { Child } from './create-issue.tsx'
import { get } from './generated.ts'
import { Issue } from './issue.tsx'
import type { PanelData, ProjectView } from './types.ts'

const MOST_LETTERS = 28

function pathOf({ key, parentKey, parentSummary }: PanelData['detail']['issue']): string {
  if (parentKey === null) return key
  const parent = parentSummary ?? parentKey
  return `${parent.length > MOST_LETTERS ? `${parent.slice(0, MOST_LETTERS - 1).trimEnd()}…` : parent} / ${key}`
}

type PanelProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void }

export function Panel({ data, projects, back, closed, onSubtask }: PanelProps) {
  const visit = useTurn()
  return (
    <SidePanel label={pathOf(data.detail.issue)} onClose={() => void visit('get', get(closed as `/${string}/board`))}>
      <Issue data={data} projects={projects} back={back} closed={closed} onSubtask={onSubtask} />
    </SidePanel>
  )
}
