import { Menu, ToggleChip, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { Reaction } from '../shared/types.ts'

export const REACTIONS = ['👍', '❤️', '🎉', '😄', '🤔', '👀']

export function Reactions({ path, reactions, act }: { path: string; reactions: Reaction[]; act: Act }) {
  const t = useT()
  const react = (emoji: string, on: boolean) => void act.run('put', `${path}/reaction`, { emoji, on })
  const used = reactions.filter((one) => one.count > 0)
  const free = REACTIONS.filter((emoji) => !used.some((one) => one.emoji === emoji))
  return (
    <>
      {used.map((one) => (
        <ToggleChip key={one.emoji} label={`${one.emoji} ${one.count}`} pressed={one.mine} onChange={(on) => react(one.emoji, on)} />
      ))}
      {free.length > 0 ? <Menu label={t('reactions.add')} icon="plus" items={free.map((emoji) => ({ id: emoji, label: emoji }))} onChoose={(emoji) => react(emoji, true)} /> : null}
    </>
  )
}
