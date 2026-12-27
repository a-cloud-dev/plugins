import type { BaseView } from '../core/session.ts'

const STEPS = { 'edit.undo': 'undo', 'edit.redo': 'redo' } as const

export type Steps = Pick<BaseView, 'undo' | 'redo'>

export const isStep = (id: string): id is keyof typeof STEPS => id in STEPS
export const hasStep = (view: Steps, id: keyof typeof STEPS): boolean => view[STEPS[id]] !== null
