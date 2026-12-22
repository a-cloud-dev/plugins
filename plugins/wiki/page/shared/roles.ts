import type { Role } from './types.ts'

export const ROLES: Role[] = ['view', 'comment', 'edit', 'admin']
export const ACCESS = ['', 'view', 'comment', 'edit']

export const readRole = (value: string): Role | null => ROLES.find((role) => role === value) ?? null
