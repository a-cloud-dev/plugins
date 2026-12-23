import type { Status } from '../generated.ts'

export const isSet = (status: Status): boolean => status.emoji !== '' || status.words !== ''

export const statusText = (status: Status): string => [status.emoji, status.words].filter((part) => part !== '').join(' ')
