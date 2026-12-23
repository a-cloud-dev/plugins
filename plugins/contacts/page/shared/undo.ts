import { useEffect, useState } from '@a-cloud/ui'

const SHOWN = 10_000

const latest = { step: '', here: '', seen: '', until: 0, acted: false }

export const acted = (): void => {
  latest.acted = true
}

export function useUndoShown(step: string, here: string): boolean {
  const [, end] = useState('')
  if (step !== latest.step) Object.assign(latest, { step, here, until: latest.acted ? Date.now() + SHOWN : 0, acted: false })
  else if (here !== latest.seen) latest.acted = false
  latest.seen = here
  const left = latest.here === here && step !== '' ? latest.until - Date.now() : 0
  useEffect(() => {
    if (left <= 0) return
    const timer = setTimeout(() => end(step), left)
    return () => clearTimeout(timer)
  }, [step, here])
  return left > 0
}
