import type { ChatMessage } from '@/types/api'

export const FILE_ROLES = ['viewer', 'editor'] as const

export type FileRole = (typeof FILE_ROLES)[number]

export function fileRoleOf(value: string): FileRole {
  return value === 'editor' ? 'editor' : 'viewer'
}

export function canSaveToFiles(message: Pick<ChatMessage, 'media' | 'redacted' | 'encrypted'>): boolean {
  return message.media !== null && !message.redacted && !message.encrypted
}

export function fileHref(id: number): string {
  return `/files/${id}`
}
