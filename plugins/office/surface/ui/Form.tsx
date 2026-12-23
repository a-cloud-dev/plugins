import type { FormEvent, ReactNode } from 'react'

type Props = { className?: string; onSend: () => void; children: ReactNode }

export function Form({ className = '', onSend, children }: Props) {
  const send = (event: FormEvent) => {
    event.preventDefault()
    event.stopPropagation()
    onSend()
  }
  return (
    <form noValidate className={`form ${className}`.trim()} onSubmit={send}>
      {children}
    </form>
  )
}
