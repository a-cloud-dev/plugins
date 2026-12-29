import { otherIn } from './doubts.ts'
import type { Memory, Partner } from './memory.ts'
import { Refused } from './post.ts'
import type { Hall } from './state.ts'

export async function bindsNew(memory: Memory, room: string, chosen: Partner): Promise<void> {
  const known = await memory.partner(room)
  if (known && known.person !== chosen.person) throw new Refused('otherPerson')
  await memory.sawSealed(room)
  if (known === null) await memory.binds(room, { ...chosen, isChosen: true })
}

export async function bindsSeen(memory: Memory, hall: Hall): Promise<void> {
  const other = otherIn(hall)
  if (other && (await memory.partner(hall.room)) === null) await memory.binds(hall.room, { ...other, isChosen: true })
}
