import { mayWrite } from './given.ts'
import { Past } from './past.ts'
import type { Workspace } from './workspace.ts'

export async function keepLast(work: Workspace, texts: readonly (readonly [string, string])[]): Promise<void> {
  if (!mayWrite(work.seen.get())) return
  const past = new Past(work.asking)
  let isLate = false
  for (const [path, words] of texts) isLate = (await past.left(path, words)) || isLate
  if (isLate) work.surface.send('left')
}

export function handOver(work: Workspace): Promise<void> {
  const texts = work.room.unkept.flatMap((id): [string, string][] => {
    const path = work.entry(id)?.path
    return path === undefined ? [] : [[path, work.text(id)?.toString() ?? '']]
  })
  return keepLast(work, texts)
}
