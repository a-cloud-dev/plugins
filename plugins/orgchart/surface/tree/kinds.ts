import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { Chart, Seat } from '../../page/shared/chart.ts'
import type { Drawing } from './layout.ts'

export type Given = { texts: Record<string, string>; part: string; own: number | null; at: number | null }
export type Area = SurfaceArea<Given>

export type Board = {
  chart: Chart
  open: Set<number>
  around: number | null
  tops: Seat[]
  drawing: Drawing
  focus: number | null
  chosen: number | null
  before: Set<number>
}

export const mayMove = (given: Given, seat: Seat): boolean => given.part === 'all' || seat.isMine
export const mayLead = (given: Given, seat: Seat): boolean => given.part === 'all' || seat.isMine || (given.part === 'below' && seat.id === given.own)

export const mayAdd = (given: Given): boolean => given.part === 'all'

export const fill = (text: string | undefined, values: Record<string, string | number>): string => (text ?? '').replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole))
