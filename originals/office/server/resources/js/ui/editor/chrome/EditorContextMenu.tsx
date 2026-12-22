import type { MouseEvent, ReactElement } from 'react'
import { ContextMenu, type MenuEntry } from '@/ui/Menu'
import { copyText, readClipboard } from '@/ui/hooks/clipboard'
import type { EngineSession } from '../engine/session'
import type { InputController } from '../input/inputController'
import { entryFor, type Runner } from '../model/commandModel'
import { runCommand } from '../model/run'

type Props = { session: EngineSession; runner: Runner; input: InputController; apple: boolean; children: ReactElement<{ onContextMenu?: (event: MouseEvent<HTMLElement>) => void }> }

function copyToClipboard(input: InputController, cut: boolean): void {
  const payload = cut ? input.cut() : input.copy()
  if (payload) void copyText(payload.text)
}

export function EditorContextMenu({ session, runner, input, apple, children }: Props) {
  const commands = session.commands()
  const known = new Map(commands.map((command) => [command.id, command]))
  const entry = (id: string): MenuEntry[] => {
    const command = known.get(id)
    return command ? [entryFor(command, runner, apple)] : []
  }
  const mod = apple ? '⌘' : 'Ctrl+'
  const clipboard: MenuEntry[] = [
    { id: 'edit.cut', label: runner.labels.command('edit.cut', 'Cut'), shortcut: `${mod}X`, disabled: runner.readOnly, onSelect: () => copyToClipboard(input, true) },
    { id: 'edit.copy', label: runner.labels.command('edit.copy', 'Copy'), shortcut: `${mod}C`, onSelect: () => copyToClipboard(input, false) },
    {
      id: 'edit.paste',
      label: runner.labels.command('edit.paste', 'Paste'),
      shortcut: `${mod}V`,
      disabled: runner.readOnly,
      onSelect: () => void readClipboard().then((content) => content && input.paste(content)),
    },
    { id: 'select.all', label: runner.labels.command('select.all', 'Select All'), shortcut: `${mod}A`, onSelect: () => runCommand(session, 'select.all') },
  ]
  const formatting = runner.adapter.context.flatMap(entry)
  const entries: MenuEntry[] = [...clipboard, ...(formatting.length > 0 ? [{ kind: 'separator' as const, id: 'sep' }, ...formatting] : [])]
  return <ContextMenu entries={entries}>{children}</ContextMenu>
}
