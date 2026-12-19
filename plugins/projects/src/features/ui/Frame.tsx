import { useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { PlusIcon } from 'lucide-react'
import type { IssueDetailView, IssueFilterView, ProjectConfigView, ProjectView } from '@/types/api'
import { useIntent } from '@/features/connect/light'
import { useAppPrimary, useAppSettings } from '@/ui/hooks/appBar'
import { NAV_SLOT, useSlot } from '@/ui/hooks/slot'
import { focusFirst, useKeyMap } from '@/ui/hooks/useHotkeys'
import { useIsTablet } from '@/ui/hooks/useMediaQuery'
import { ResizablePane } from '@/ui/ResizablePane'
import { useProjectsT } from '../messages'
import { mayAdminister } from '../model/meta'
import { goTo } from '../model/nav'
import { openCreate, useCreateRequest } from '../state/create'
import { ScopeProvider } from '../state/context'
import { CommandMenu } from './CommandMenu'
import { CreateIssueDialog } from './CreateIssueDialog'
import { IssuePanel } from './IssuePanelLazy'
import { Nav } from './Nav'

type Props = {
  projects: ProjectView[]
  filters: IssueFilterView[]
  project?: ProjectView
  config?: ProjectConfigView
  issue?: IssueDetailView | null
  children: ReactNode
}

export function Frame({ projects, filters, project, config, issue, children }: Props) {
  const t = useProjectsT()
  const navSlot = useSlot(NAV_SLOT)
  const narrow = useIsTablet()
  const request = useCreateRequest()
  const [commands, setCommands] = useState(false)
  useAppPrimary({ label: t('prj.issue.create'), icon: PlusIcon, run: () => openCreate({ project: project?.id ?? null }) })
  useAppSettings(project && mayAdminister(project.role) ? () => goTo(`/projects/${project.key}/settings`) : null)
  useIntent('projects', (intent) => openCreate({ project: project?.id ?? null, summary: intent.summary, description: intent.description }))
  useKeyMap({
    c: () => openCreate({ project: project?.id ?? null }),
    '/': () => (focusFirst('#main [role="search"] input') ? undefined : goTo('/projects/search')),
    '.': () => setCommands(true),
  })
  const scoped = project && config
  const body = (
    <div className="relative flex h-full min-h-0">
      <div className="scroll-thin flex min-w-0 flex-1 flex-col overflow-y-auto">{children}</div>
      {scoped && issue ? (
        <ResizablePane storageKey="projects-issue" side="right" defaultWidth={480} minWidth={320} maxWidth={720} disabled={narrow} aria-label={issue.issue.key} className="absolute inset-0 z-20 w-full border-l border-border bg-background lg:static lg:w-panel">
          <div className="scroll-thin min-h-0 flex-1 overflow-y-auto">
            <IssuePanel key={issue.issue.id} detail={issue} panel />
          </div>
        </ResizablePane>
      ) : null}
    </div>
  )
  return (
    <>
      {navSlot ? createPortal(<Nav projects={projects} filters={filters} />, navSlot) : null}
      {scoped ? <ScopeProvider project={project} config={config}>{body}</ScopeProvider> : body}
      {request ? <CreateIssueDialog key={`${request.summary ?? ''}:${request.description ?? ''}`} request={request} projects={projects} current={project ?? null} config={config ?? null} /> : null}
      {commands ? <CommandMenu projects={projects} onClose={() => setCommands(false)} /> : null}
    </>
  )
}
