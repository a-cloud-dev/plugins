import type { ScheduleAnchor } from './types'

const GAP = 8
const MAX_SHARE = 0.4

export const isTooWide = (width: number, room: number): boolean => width > room * MAX_SHARE

export function besideEntry(element: Element | null | undefined, point: ScheduleAnchor, room: number): ScheduleAnchor {
  const rect = element?.getBoundingClientRect()
  if (!rect || isTooWide(rect.width, room)) return point
  const isRightHalf = rect.left + rect.width / 2 > room / 2
  return isRightHalf ? { x: rect.left - GAP, y: rect.top, side: 'left' } : { x: rect.right + GAP, y: rect.top, side: 'right' }
}
