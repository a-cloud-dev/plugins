import type { ReactNode } from 'react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { BoardView, IssueDetailView, IssueFilterView, ProjectConfigView, ProjectView } from '@/types/api'
import { Board as BoardScreen, ProjectPage, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; board: BoardView; issue: IssueDetailView | null; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Board({ project, config, board, issue, projects, filters }: Props) {
  const t = useProjectsT()
  return (
    <ProjectPage title={t('prj.tab.board')} projects={projects} filters={filters} project={project} config={config} issue={issue}>
      <BoardScreen board={board} selected={issue?.issue.key ?? null} />
    </ProjectPage>
  )
}

Board.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
