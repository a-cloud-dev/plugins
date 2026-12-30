import { isRecord, text } from './fields.ts'
import { Past } from './past.ts'
import { difference, textOf } from './shared.ts'
import type { Workspace } from './workspace.ts'

const LOOK_MS = 100
const MOST_LOOKS = 100

async function isThere(work: Workspace, id: string): Promise<boolean> {
  for (let look = 0; look < MOST_LOOKS && !work.text(id); look += 1) await new Promise((resolve) => setTimeout(resolve, LOOK_MS))
  return work.text(id) !== undefined
}

export async function renew(work: Workspace, data: unknown): Promise<boolean> {
  const fresh = Array.isArray(data) ? data.filter(isRecord).map(({ id, body }) => ({ id: String(id), body: text(body) })) : []
  if (!(await new Past(work.asking).keep(() => work.room.still()))) return false
  let isDone = true
  for (const { id, body } of fresh) {
    const now = (await isThere(work, id)) ? work.text(id) : undefined
    if (now) work.write(id, difference(now, textOf(body)))
    else isDone = false
  }
  return isDone
}
