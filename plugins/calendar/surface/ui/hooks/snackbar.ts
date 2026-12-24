import type { MouseEvent } from 'react'
import { toast } from 'sonner'

type Action = { label: string; run: () => void }
type Options = { action?: Action; second?: Action; tone?: 'neutral' | 'error'; durationMs?: number; id?: string }

let shown: string | number | null = null

function leaving(run: () => void): (event: MouseEvent<HTMLButtonElement>) => void {
  return (event) => {
    event.currentTarget.blur()
    run()
  }
}

export function dismissSnackbar(id?: string | number): void {
  toast.dismiss(id)
}

export function notify(message: string, options: Options = {}): void {
  const { action, second, id, tone = 'neutral', durationMs = action ? 8000 : 5000 } = options
  const settings = { id, duration: durationMs, action: action ? { label: action.label, onClick: action.run } : undefined, cancel: second ? { label: second.label, onClick: leaving(second.run) } : undefined }
  if (shown !== null && shown !== id) toast.dismiss(shown)
  shown = tone === 'error' ? toast.error(message, settings) : toast(message, settings)
}

export function notifyError(message: string, action?: Options['action']): void {
  notify(message, { tone: 'error', durationMs: action ? 60_000 : 8000, action })
}
