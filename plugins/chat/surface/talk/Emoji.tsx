import { useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { EMOJI, findEmoji } from '../../page/shared/emoji.ts'
import { useLink } from './context.ts'
import { Popup } from './Popup.tsx'

const COLUMNS = 9

type Props = { anchor: RefObject<HTMLElement | null>; onChoose: (sign: string) => void; onClose: () => void }

export function Emoji({ anchor, onChoose, onClose }: Props) {
  const { t } = useLink()
  const [typed, setTyped] = useState('')
  const grid = useRef<HTMLDivElement>(null)
  const shown = typed.trim() === '' ? EMOJI : findEmoji(typed.trim(), 81)
  const choose = (sign: string) => {
    onClose()
    onChoose(sign)
  }
  const move = (event: KeyboardEvent) => {
    const steps: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: COLUMNS, ArrowUp: -COLUMNS }
    const step = steps[event.key]
    if (step === undefined) return
    const buttons = [...(grid.current?.querySelectorAll('button') ?? [])]
    const at = buttons.findIndex((one) => one === document.activeElement)
    if (at < 0 && step !== COLUMNS) return
    event.preventDefault()
    buttons[at < 0 ? 0 : Math.max(0, Math.min(buttons.length - 1, at + step))]?.focus()
  }
  return (
    <Popup anchor={anchor} label={t('react.more')} onClose={onClose}>
      <div className="emoji" onKeyDown={move}>
        <input
          autoFocus
          value={typed}
          placeholder={t('react.find')}
          aria-label={t('react.find')}
          onChange={(event) => setTyped(event.target.value)}
          onKeyDown={(event) => {
            const [first] = shown
            if (event.key !== 'Enter' || !first) return
            event.preventDefault()
            choose(first.sign)
          }}
        />
        <div ref={grid} className="grid">
          {shown.map(({ sign, names }) => <button key={sign} type="button" title={names[0]} aria-label={names[0]} onClick={() => choose(sign)}>{sign}</button>)}
        </div>
      </div>
    </Popup>
  )
}
