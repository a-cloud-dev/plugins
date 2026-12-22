import type { MessageKey } from '@/i18n'
import type { OfficeIconName } from '../icons/OfficeIcon'

export type Shortcut = { key: string; mod?: boolean; shift?: boolean; alt?: boolean }

export type CommandDef = {
  id: string
  label: MessageKey
  icon?: OfficeIconName
  shortcut?: Shortcut
  alsoWith?: readonly Shortcut[]
}

export type BoundCommand = {
  id: string
  label: MessageKey
  icon?: OfficeIconName
  shortcut?: Shortcut
  alsoWith: readonly Shortcut[]
  visible: boolean
  enabled: boolean
  active: boolean
  run: () => void
}

export type CommandState = {
  active?: ReadonlySet<string>
  disabled?: ReadonlySet<string>
  hidden?: ReadonlySet<string>
}

export type CommandHandlers = Readonly<Record<string, () => void>>
