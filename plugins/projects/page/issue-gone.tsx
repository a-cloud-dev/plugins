import { Button, Empty, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { useText } from './model.ts'
import { Shell } from './shell.tsx'
import type { Frame, ProjectView } from './types.ts'

export function IssueGone({ frame, project, issue }: { frame: Frame; project: ProjectView; issue: string }) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const back = get(`/${project.key}/issues`)
  return (
    <Shell frame={frame} title={issue} active="issue" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="issues" back={back} />
      <Empty icon="search" title={t('prj.gone.title', { key: issue })} body={t('prj.gone.body')}>
        <Button variant="filled" onPress={() => void visit('get', back)}>{t('prj.gone.list')}</Button>
      </Empty>
    </Shell>
  )
}
