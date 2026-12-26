import { CommandPicker, useState } from '@a-cloud/ui'
import type { Command } from './commands.ts'
import { Key } from './key.tsx'
import { useText } from './model.ts'

export function CommandMenu({ commands, run }: { commands: () => Command[]; run: (id: string) => void }) {
  const t = useText()
  const [open, setOpen] = useState(false)
  const choose = (id: string) => {
    setOpen(false)
    run(id)
  }
  return (
    <>
      <Key keys="." label={t('prj.command.title')} onPress={() => setOpen(true)} />
      <CommandPicker label={t('prj.command.title')} open={open} placeholder={t('prj.command.placeholder')} empty={t('prj.command.empty')} options={open ? commands() : []} onChoose={choose} onClose={() => setOpen(false)} />
    </>
  )
}
