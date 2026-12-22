import type { ProjectView } from './types.ts'

export function projectHome(project: ProjectView): `/${string}/board` | `/${string}/backlog` {
  return project.kind === 'scrum' ? `/${project.key}/backlog` : `/${project.key}/board`
}
