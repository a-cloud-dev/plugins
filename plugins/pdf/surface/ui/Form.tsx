import type { HTMLAttributes, KeyboardEvent, MouseEvent } from 'react'

type Props = Omit<HTMLAttributes<HTMLDivElement>, 'onSubmit' | 'onClick'> & { onSubmit: () => void }

export function Form({ onSubmit, onKeyDown, children, ...rest }: Props) {
  const press = (event: MouseEvent) => {
    if (event.target instanceof Element && event.target.closest('button[type=submit]')) onSubmit()
  }
  const key = (event: KeyboardEvent<HTMLDivElement>) => {
    onKeyDown?.(event)
    if (event.key !== 'Enter' || event.defaultPrevented || !(event.target instanceof HTMLInputElement) || event.target.type === 'button') return
    event.preventDefault()
    onSubmit()
  }
  return (
    <div role="form" {...rest} onClick={press} onKeyDown={key}>
      {children}
    </div>
  )
}
