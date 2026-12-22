import type { ReactNode } from 'react'
import type { MessageKey } from '@/i18n'
import type { OfficeIconName } from '../icons/OfficeIcon'

export type EditorKind = 'docs' | 'sheets' | 'slides'

export type OfficeUser = { id: number; name: string }

export type OfficeFileInfo = { id: string; name: string; kind: EditorKind; starred: boolean; folder: string }

export type MenuNode =
  | { kind: 'command'; id: string }
  | { kind: 'separator' }
  | { kind: 'submenu'; label: MessageKey; icon?: OfficeIconName; entries: readonly MenuNode[] }
  | { kind: 'custom'; id: string }

export type MenuSpec = { id: string; label: MessageKey; entries: readonly MenuNode[] }

export type ToolOption = { id: string; label: string; icon?: OfficeIconName; selected?: boolean; onSelect: () => void }

export type ToolItem =
  | { kind: 'divider'; id: string }
  | { kind: 'button'; id: string; icon: OfficeIconName; label: string; hint?: string; active?: boolean; disabled?: boolean; editing?: boolean; onPress: () => void }
  | { kind: 'text'; id: string; label: string; disabled?: boolean; onPress: () => void }
  | { kind: 'dropdown'; id: string; icon: OfficeIconName; label: string; options: readonly ToolOption[]; disabled?: boolean; editing?: boolean }
  | { kind: 'select'; id: string; label: string; value: string; width: number; options: readonly ToolOption[]; disabled?: boolean; editing?: boolean }
  | { kind: 'custom'; id: string; width: number; render: () => ReactNode; editing?: boolean }
  | { kind: 'color'; id: string; icon: OfficeIconName; label: string; value: string | null; resetLabel: string; documentColors?: () => string[]; onPick: (color: string | null) => void; editing?: boolean }
  | { kind: 'stepper'; id: string; label: string; value: number; min: number; max: number; onChange: (value: number) => void; editing?: boolean }

export type ModeId = 'edit' | 'view'

export type ShellSlots = { header?: ReactNode; belowToolbar?: ReactNode }
