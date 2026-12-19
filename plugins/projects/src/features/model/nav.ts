import { router } from '@inertiajs/react'

export function issueUrl(project: string, key: string): string {
  return `/projects/${project}/issues/${key}`
}

export function boardUrl(project: string): string {
  return `/projects/${project}/board`
}

export function withParam(url: string, name: string, value: string | null): string {
  const parsed = new URL(url, 'http://local')
  if (value) parsed.searchParams.set(name, value)
  else parsed.searchParams.delete(name)
  return `${parsed.pathname}${parsed.search}`
}

export function openPanel(url: string, key: string | null): void {
  router.visit(withParam(url, 'issue', key), { preserveState: true, preserveScroll: true, replace: true })
}

export const PAGE_DATA: readonly string[] = ['issue', 'projects', 'filters', 'project', 'config', 'board', 'backlog', 'result', 'error', 'work', 'epics', 'progress', 'report', 'releases', 'gadgets', 'notices']

export function reload(...only: string[]): void {
  router.reload({ only: [...PAGE_DATA, ...only] })
}

export function goTo(url: string): void {
  router.visit(url)
}
