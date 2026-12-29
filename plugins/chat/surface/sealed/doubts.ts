import type { Hall } from './state.ts'
import type { Standing } from './keys.ts'
import type { Memory, Partner } from './memory.ts'

export type Doubt = { why: 'many' | 'alone' | 'other' | 'same' | 'namesake'; before: string; now: Partner | null }

export const otherIn = ({ me, people }: Hall): Partner | null => {
  const [other, ...more] = people.filter((one) => one.person !== me)
  return other && more.length === 0 && people.length === 2 ? other : null
}

export async function doubtIn(memory: Memory, hall: Hall): Promise<Doubt | null> {
  const [now, known] = [otherIn(hall), await memory.partner(hall.room)]
  const before = known?.name ?? ''
  if (now === null) return { why: hall.people.length > 2 ? 'many' : 'alone', before, now }
  if (known && known.person !== now.person) return { why: before === now.name ? 'same' : 'other', before, now }
  if (known && !known.isChosen) return null
  return (await memory.namesake(now)) ? { why: 'namesake', before: now.name, now } : null
}

export async function rememberedIn(memory: Memory, me: string, standing: Standing[], names: Partner[]): Promise<Standing[]> {
  const all: Standing[] = []
  for (const one of standing) {
    const known = one.person === me ? null : await memory.person(one.person)
    const name = names.find(({ person }) => person === one.person)?.name ?? ''
    if (one.person !== me && known === null && one.identity !== null) await memory.trusts(one.person, { identity: one.identity, name })
    all.push(known && one.identity !== null && known.identity !== one.identity ? { ...one, isOther: true } : one)
  }
  return all
}
