import type { KeyboardEvent, MouseEvent, ReactNode } from 'react'

type Props = { className?: string; onSend: () => void; children: ReactNode }

const SEND = 'button[data-send]'

export function Form({ className = '', onSend, children }: Props) {
  const click = (event: MouseEvent) => {
    if (!(event.target as Element).closest(SEND)) return
    event.stopPropagation()
    onSend()
  }
  const press = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' || event.defaultPrevented || event.nativeEvent.isComposing || !(event.target instanceof HTMLInputElement)) return
    event.preventDefault()
    event.stopPropagation()
    if (!event.currentTarget.querySelector(`${SEND}:disabled`)) onSend()
  }
  return (
    <div role="form" className={`form ${className}`.trim()} onClick={click} onKeyDown={press}>
      {children}
    </div>
  )
}
