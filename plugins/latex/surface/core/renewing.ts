import { isRecord, text } from './fields.ts'
import { mayWrite } from './given.ts'
import { Past } from './past.ts'
import { difference, textOf } from './shared.ts'
import type { Workspace } from './workspace.ts'

const LEFT_MS = 10_000
const GONE_MS = 60_000
const LOOK_MS = 100
const MOST_LOOKS = 100
const MOST_LOOKS_AT_PART = 900

async function isThere(work: Workspace, id: string): Promise<boolean> {
  const isPart = () => work.room.leftOver.includes(id)
  for (let look = 0; look < (isPart() ? MOST_LOOKS_AT_PART : MOST_LOOKS) && (!work.text(id) || isPart()); look += 1) await new Promise((resolve) => setTimeout(resolve, LOOK_MS))
  return work.text(id) !== undefined && !isPart()
}

export class Rescue {
  private readonly watched = new Set<string>()
  private readonly work: Workspace

  constructor(work: Workspace) {
    this.work = work
  }

  look(): void {
    for (const id of this.work.room.leftOver) if (!this.watched.has(id)) void this.watch(id)
    for (const id of this.work.room.ids) if (!this.work.entry(id) && !this.watched.has(id)) void this.forget(id)
  }

  private async forget(id: string): Promise<void> {
    this.watched.add(id)
    await new Promise((resolve) => setTimeout(resolve, GONE_MS))
    if (!this.work.entry(id)) this.work.room.drop(id)
    this.watched.delete(id)
  }

  private async watch(id: string): Promise<void> {
    this.watched.add(id)
    const before = this.work.text(id)?.length
    await new Promise((resolve) => setTimeout(resolve, LEFT_MS))
    const isLeft = this.work.room.leftOver.includes(id) && this.work.text(id)?.length === before
    if (isLeft && mayWrite(this.work.seen.get())) await new Past(this.work.asking).bring(id, () => this.work.room.still()).catch(() => undefined)
    this.watched.delete(id)
    this.look()
  }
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
