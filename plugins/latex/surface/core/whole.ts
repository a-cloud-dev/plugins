import type { Workspace } from './workspace.ts'

const LOOK_MS = 200
const MOST_MS = 30_000

export async function whole({ room }: Pick<Workspace, 'room'>): Promise<boolean> {
  for (let waited = 0; waited < MOST_MS && room.leftOver.length > 0; waited += LOOK_MS) await new Promise((resolve) => setTimeout(resolve, LOOK_MS))
  return room.leftOver.length === 0
}
