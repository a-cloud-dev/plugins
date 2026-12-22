import { useT, type MessageKey } from '@/i18n'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { formatShortcut, type ShortcutStyle } from '../commands/shortcuts'
import { SHARED_COMMANDS } from '../commands/definitions'
import type { BoundCommand, Shortcut } from '../commands/types'
import { useShortcutStyle } from './shortcutStyle'

const OWN_GROUPS: Readonly<Record<string, MessageKey>> = { docs: 'office.shortcuts.docs', sheets: 'office.shortcuts.sheets', slides: 'office.shortcuts.slides' }
const SHARED_IDS: ReadonlySet<string> = new Set(SHARED_COMMANDS.map((command) => command.id))

type Row = { id: string; label: MessageKey; keys: string[] }
type Group = { id: string; title: MessageKey; rows: Row[] }

function keysOf(command: BoundCommand, style: ShortcutStyle): string[] {
  const all: Shortcut[] = command.shortcut ? [command.shortcut, ...command.alsoWith] : [...command.alsoWith]
  return all.map((shortcut) => formatShortcut(shortcut, style))
}

export function shortcutGroups(commands: ReadonlyMap<string, BoundCommand>, kind: string, style: ShortcutStyle): Group[] {
  const rows = [...commands.values()].filter((command) => command.visible && (command.shortcut || command.alsoWith.length > 0)).map((command) => ({ id: command.id, label: command.label, keys: keysOf(command, style) }))
  const general = rows.filter((row) => SHARED_IDS.has(row.id))
  const own = rows.filter((row) => !SHARED_IDS.has(row.id))
  const groups: Group[] = [
    { id: 'general', title: 'office.shortcuts.general', rows: general },
    { id: kind, title: OWN_GROUPS[kind] ?? 'office.shortcuts.docs', rows: own },
  ]
  return groups.filter((group) => group.rows.length > 0)
}

type Props = { commands: ReadonlyMap<string, BoundCommand>; kind: string; onClose: () => void }

export function ShortcutsDialog({ commands, kind, onClose }: Props) {
  const t = useT()
  const style = useShortcutStyle()
  const groups = shortcutGroups(commands, kind, style)
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('office.cmd.shortcuts')}
      closeLabel={t('office.common.close')}
      width={560}
      actions={
        <Button variant="text" onClick={onClose}>
          {t('office.common.close')}
        </Button>
      }
    >
      {groups.length === 0 ? (
        <p className="text-base text-muted-foreground">{t('office.shortcuts.empty')}</p>
      ) : (
        <div className="flex max-h-96 flex-col gap-4 overflow-y-auto pr-1">
          {groups.map((group) => (
            <section key={group.id} aria-label={t(group.title)}>
              <h3 className="pb-1 text-xs font-medium text-muted-foreground">{t(group.title)}</h3>
              <ul className="divide-y divide-border">
                {group.rows.map((row) => (
                  <li key={row.id} className="flex h-row items-center justify-between gap-4 text-sm">
                    <span className="truncate">{t(row.label)}</span>
                    <span className="flex shrink-0 gap-1">
                      {row.keys.map((keys) => (
                        <kbd key={keys} className="rounded-sm border border-border bg-muted px-1.5 py-0.5 font-sans text-xs text-muted-foreground">
                          {keys}
                        </kbd>
                      ))}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          ))}
        </div>
      )}
    </Dialog>
  )
}
