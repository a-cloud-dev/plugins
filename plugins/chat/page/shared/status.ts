import type { Status } from '../generated.ts'

export const PRESENCES = ['available', 'busy', 'dnd', 'back', 'away', 'offline'] as const

export const isSet = (status: Status): boolean => status.emoji !== '' || status.words !== ''

export const statusText = (status: Status): string => [status.emoji, status.words].filter((part) => part !== '').join(' ')

export const SIGNAL_OF: Record<string, 'green' | 'red' | 'amber' | 'gray'> = { available: 'green', busy: 'red', call: 'red', dnd: 'red', back: 'amber', away: 'amber', offline: 'gray' }

export const presenceText = (status: Status, t: (key: string) => string): string => (status.presence in SIGNAL_OF && status.presence !== 'available' ? t(`presence.${status.presence}`) : '')
