import { Hotkey, SidePanel } from '@a-cloud/ui'
import { BESIDE, useTurn } from './act.ts'
import type { Child } from './create-issue.tsx'
import { get } from './generated.ts'
import { Issue } from './issue.tsx'
import { useText } from './model.ts'
import type { PanelData, ProjectView } from './types.ts'

const MOST_LETTERS = 28

function pathOf({ key, parentKey, parentSummary }: PanelData['detail']['issue']): string {
  if (parentKey === null) return key
  const parent = parentSummary ?? parentKey
  return `${key} · ${parent.length > MOST_LETTERS ? `${parent.slice(0, MOST_LETTERS - 1).trimEnd()}…` : parent}`
}

type PanelProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void }

export function Panel({ data, projects, back, closed, onSubtask }: PanelProps) {
  const t = useText()
  const visit = useTurn()
  const { project, detail } = data
  const close = () => void visit('get', get(closed as `/${string}/board`), undefined, BESIDE)
  return (
    <SidePanel linked label={pathOf(detail.issue)} actions={[{ id: 'open', label: t('prj.issue.openFull') }]} onAction={() => void visit('get', get(`/${project.key}/issues/${detail.issue.key}`))} onClose={close}>
      <Hotkey keys="escape" label={t('prj.issue.close')} onPress={close} />
      <Issue data={data} projects={projects} back={back} closed={closed} onSubtask={onSubtask} />
    </SidePanel>
  )
}
