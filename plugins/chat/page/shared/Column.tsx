import { ListColumn, useNarrow, useT } from '@a-cloud/ui'
import { Area } from '../room/Area.tsx'
import type { Frame } from '../generated.ts'
import type { Act } from './act.ts'
import type { Does } from './keys.ts'
import type { Rail } from './rail.ts'

type Props = { frame: Frame; act: Act; area: Rail['area']; does: Does; room?: string }

export function Column({ frame, act, area, does, room = '' }: Props) {
  const t = useT()
  const isNarrow = useNarrow()
  const nothing = () => undefined
  return (
    <ListColumn label={t(`nav.${area}`)} open onBack={() => act.go(area === 'teams' ? '/teams' : '/')}>
      {isNarrow ? null : <Area frame={frame} area={area} data={null} notices={null} calls={null} act={act} onWish={nothing} onCopy={nothing} onKey={(name, value) => does[name]?.(value)} barred={false} beside={room} />}
    </ListColumn>
  )
}
