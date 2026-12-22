import type { MessageKey } from '@/i18n'
import type { OfficeIconName } from '../icons/OfficeIcon'
import type { MenuNode } from './types'

export const cmd = (id: string): MenuNode => ({ kind: 'command', id })
export const SEP: MenuNode = { kind: 'separator' }
export const sub = (label: MessageKey, ...entries: MenuNode[]): MenuNode => ({ kind: 'submenu', label, entries })
export const subi = (label: MessageKey, icon: OfficeIconName, ...entries: MenuNode[]): MenuNode => ({ kind: 'submenu', label, icon, entries })
export const custom = (id: string): MenuNode => ({ kind: 'custom', id })
export const cmds = (...ids: string[]): MenuNode[] => ids.map(cmd)
