import type { ProjectView } from './types.ts'

export function projectHome(project: ProjectView): `/${string}/board` | `/${string}/backlog` {
  return project.kind === 'scrum' ? `/${project.key}/backlog` : `/${project.key}/board`
}

const NAV_PROJECTS = 6

export function listedOf(projects: ProjectView[], current: ProjectView | undefined): ProjectView[] {
  const starred = projects.filter((project) => project.starred)
  const others = projects.filter((project) => !project.starred)
  const listed = [...starred, ...others.slice(0, Math.max(0, NAV_PROJECTS - starred.length))]
  return current === undefined || listed.some((project) => project.id === current.id) ? listed : [...listed, current]
}
