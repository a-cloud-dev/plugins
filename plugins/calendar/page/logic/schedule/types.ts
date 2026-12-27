import type { Signal } from '../theme/signal'

export type Interval = { start: number; end: number; allDay: boolean }

export type ScheduleSpan = { start: string; end: string; allDay: boolean }

export type ScheduleEntry = ScheduleSpan & {
  key: string
  title: string
  color: Signal
  state: 'firm' | 'tentative' | 'unanswered'
  editable: boolean
  declined?: boolean
  check?: 'open' | 'done'
  detail?: string
  bufferMinutes?: number
}

export type ScheduleAnchor = { x: number; y: number; side?: 'left' | 'right' }

export type ScheduleChange = { kind: 'move' | 'resize'; copy: boolean }
