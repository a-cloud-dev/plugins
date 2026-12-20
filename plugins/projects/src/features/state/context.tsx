import { createContext, useContext, type ReactNode } from 'react'
import { usePage } from '@inertiajs/react'
import type { ProjectConfigView, ProjectView } from '@/types/api'
import { useProjectsT, type ProjectsTranslator } from '../messages'
import { lookupOf, mayEdit, type Lookup } from '../model/meta'
import { openPanel } from '../model/nav'

export type ProjectScope = {
  project: ProjectView
  config: ProjectConfigView
  lookup: Lookup
  canEdit: boolean
  t: ProjectsTranslator
  open: (key: string | null) => void
}

const Scope = createContext<ProjectScope | null>(null)

export function ScopeProvider({ project, config, children }: { project: ProjectView; config: ProjectConfigView; children: ReactNode }) {
  const t = useProjectsT()
  const { url } = usePage()
  const value: ProjectScope = { project, config, lookup: lookupOf(config), canEdit: mayEdit(project.role), t, open: (key) => openPanel(url, key) }
  return <Scope.Provider value={value}>{children}</Scope.Provider>
}

export function useScope(): ProjectScope {
  const scope = useContext(Scope)
  if (!scope) throw new Error('outside of a project')
  return scope
}
