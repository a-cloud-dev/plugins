import type { ChatMember } from '@/types/api'

export const ROLES = ['member', 'moderator', 'admin'] as const

export type Role = (typeof ROLES)[number]

export function roleOf(member: Pick<ChatMember, 'role'>): Role {
  return ROLES.find((role) => role === member.role) ?? 'member'
}

export function canChangeRole(member: Pick<ChatMember, 'membership' | 'username'>, selfUsername: string | null, canManage: boolean): boolean {
  return canManage && member.membership === 'join' && member.username !== selfUsername
}

export function canModerate(member: Pick<ChatMember, 'membership' | 'username' | 'role'>, selfUsername: string | null, canManage: boolean): boolean {
  return canManage && member.username !== selfUsername && member.membership !== 'ban'
}

export function groupMembers(members: readonly ChatMember[]): { active: ChatMember[]; banned: ChatMember[] } {
  return {
    active: members.filter((member) => member.membership === 'join' || member.membership === 'invite'),
    banned: members.filter((member) => member.membership === 'ban'),
  }
}

export type NotifyMode = 'all' | 'mentions' | 'mute'

export function notifyModeOf(value: string): NotifyMode {
  return value === 'mentions' || value === 'mute' ? value : 'all'
}
