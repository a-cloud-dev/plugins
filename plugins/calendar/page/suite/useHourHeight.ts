import { useEffect, useRef, useState } from '@a-cloud/ui'
import type { CalendarPrefs } from '@/app/state/prefs'

const LEAST = 24
const MOST = 120
const STEP = 12
const SAVE_MS = 600

const within = (height: number) => Math.min(MOST, Math.max(LEAST, Math.round(height)))

export type HourHeight = { shown: number; grow: (() => void) | null; shrink: (() => void) | null; show: (height: number) => void }

export function useHourHeight(prefs: CalendarPrefs, onFailed: () => void): HourHeight {
  const [height, setHeight] = useState(prefs.hourHeight)
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const latest = useRef(prefs)
  latest.current = prefs
  useEffect(() => () => clearTimeout(timer.current), [])
  const put = (next: number) => {
    setHeight(within(next))
    clearTimeout(timer.current)
    timer.current = setTimeout(() => void latest.current.update({ hourHeight: within(next) }).catch(onFailed), SAVE_MS)
  }
  const shown = within(height)
  return {
    shown,
    grow: height < MOST ? () => put(height + STEP) : null,
    shrink: shown > LEAST ? () => put(height - STEP) : null,
    show: put,
  }
}
