import type { Workspace } from './workspace.ts'

export function landed(work: Workspace, goal: string): void {
  const [kind, id = ''] = goal.split(':')
  if (kind === 'file' && work.entry(id)?.kind === 'text') work.open(id)
  const remark = kind === 'remark' ? work.seen.get().remarks.find((one) => one.id === id) : undefined
  if (!remark) return
  work.talk.look(remark)
  work.talk.choose(remark.id)
}
