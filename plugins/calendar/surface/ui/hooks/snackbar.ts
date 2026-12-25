import type { MouseEvent } from 'react'
import { toast } from 'sonner'

type Action = { label: string; run: () => void }
type Options = { action?: Action; second?: Action; tone?: 'neutral' | 'error'; durationMs?: number; id?: string; onGone?: () => void }

let shown: string | number | null = null
let gone: (() => void) | undefined

function leaving(run: () => void): (event: MouseEvent<HTMLButtonElement>) => void {
  return (event) => {
    event.currentTarget.blur()
    run()
  }
}

export function notify(message: string, options: Options = {}): void {
  const { action, second, id, onGone, tone = 'neutral', durationMs = action ? 8000 : 5000 } = options
  gone?.()
  gone = onGone
  const run = () => {
    action?.run()
    onGone?.()
  }
  const settings = { id, duration: durationMs, onDismiss: onGone, onAutoClose: onGone, action: action ? { label: action.label, onClick: run } : undefined, cancel: second ? { label: second.label, onClick: leaving(second.run) } : undefined }
  if (shown !== null && shown !== id) toast.dismiss(shown)
  shown = tone === 'error' ? toast.error(message, settings) : toast(message, settings)
}

export function notifyError(message: string, action?: Options['action'], onGone?: () => void): void {
  notify(message, { tone: 'error', durationMs: action ? 60_000 : 8000, action, onGone })
}
