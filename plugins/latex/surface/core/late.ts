import { mayWrite } from './given.ts'
import { Past } from './past.ts'
import type { Workspace } from './workspace.ts'

export async function handOver(work: Workspace): Promise<void> {
  if (!mayWrite(work.seen.get())) return
  const past = new Past(work.asking)
  let isLate = false
  for (const id of work.room.unkept) {
    const path = work.entry(id)?.path
    if (path !== undefined) isLate = (await past.left(path, work.text(id)?.toString() ?? '')) || isLate
  }
  if (isLate) work.surface.send('left')
}
