import { useShared } from '@a-cloud/ui'
import type { Seat } from './chart.ts'

export type Filter = { department: string; place: string; open: boolean }
export const EVERYTHING: Filter = { department: '', place: '', open: false }
export const WITHOUT = ' '

export const useFilter = () => useShared<Filter>('filter', EVERYTHING)

export const passes = (seat: Seat, { department, place, open }: Filter): boolean =>
  (department === '' || seat.department === department.trim()) && (place === '' || seat.place === place) && (!open || seat.people.length === 0)
