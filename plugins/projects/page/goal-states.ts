import type { ComponentProps } from '@a-cloud/ui'

type Signal = NonNullable<ComponentProps<'StatusChip'>['signal']>

export const GOAL_STATES: Record<string, Signal> = { pending: 'gray', onTrack: 'green', atRisk: 'amber', offTrack: 'red', paused: 'gray', done: 'blue', dropped: 'gray' }
