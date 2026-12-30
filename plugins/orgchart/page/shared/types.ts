import type { Frame, Sitting } from '../generated.ts'

export type { Ahead, Board, Card, Changes, Difference, Exchange, Export, Frame, ImportLine, InFiles, Named, Preview, Problem, Settings, Sitting, Start, Step } from '../generated.ts'

export type Candidate = { id: string; name: string; seat: number | null }
export type Done = { step: string; seat: number; planned: number | null }
export type Patch = { title?: string; department?: string; place?: string; lead?: number; second?: number; deputy?: number; roles?: string[]; holders?: Sitting[] }

export type Place = 'chart' | 'departments' | 'people' | 'changes' | 'exchange' | 'export' | 'settings'

const address = (id: number, values: Record<string, string>) => {
  const query = Object.entries(values)
    .filter(([, value]) => value !== '')
    .map(([key, value]) => `${key}=${encodeURIComponent(value)}`)
    .join('&')
  return `/c/${id}${query === '' ? '' : `?${query}`}`
}

export const boardPath = (id: number, show: string, at?: number | null): string => address(id, { show: show === 'chart' ? '' : show, at: at ? String(at) : '' })

export const exportPath = (id: number, from: number): string => `/c/${id}/export?from=${from}`

export const mayMove = (frame: Frame, isMine: boolean): boolean => frame.part === 'all' || isMine
export const mayLead = (frame: Frame, seat: { id: number; isMine: boolean }): boolean => mayMove(frame, seat.isMine) || (frame.part === 'below' && seat.id === frame.own)
