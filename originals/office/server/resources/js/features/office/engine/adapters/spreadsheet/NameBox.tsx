import { useState } from 'react'
import { ChevronDownIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { Command, CommandEmpty, CommandGroup, CommandItem, CommandList } from '@/ui/CommandListBox'
import { PlainInput } from '@/ui/Fields'
import { Popover } from '@/ui/Popover'
import { ToolbarButton } from '@/ui/kit'
import { goTo } from './edit'
import type { EngineSession } from '@/ui/editor/engine/session'
import type { GridView } from './types'

type Props = { session: EngineSession; view: GridView }

export function NameBox({ session, view }: Props) {
  const t = useT()
  const [open, setOpen] = useState(false)
  const go = (reference: string) => {
    setOpen(false)
    if (reference.trim()) void goTo(session, reference)
  }
  return (
    <Popover
      open={open}
      onOpenChange={setOpen}
      align="start"
      flush
      label={t('office.grid.names')}
      className="w-64"
      anchor={
        <div className="relative w-24 shrink-0">
          <PlainInput
            key={`${view.active}:${view.revision}`}
            aria-label={t('office.grid.reference')}
            data-testid="name-box"
            className="pr-7 text-sm tabular-nums"
            defaultValue={view.active}
            onKeyDown={(event) => {
              if (event.key === 'Enter') go(event.currentTarget.value)
              if (event.key === 'Escape') event.currentTarget.value = view.active
            }}
          />
          <ToolbarButton label={t('office.grid.names')} icon={<ChevronDownIcon className="size-4" />} className="absolute inset-y-0 right-0" tabIndex={-1} onClick={() => setOpen(!open)} />
        </div>
      }
    >
      <Command>
        <CommandList>
          <CommandEmpty>{t('office.grid.noNames')}</CommandEmpty>
          {view.names.length > 0 ? (
            <CommandGroup heading={t('office.grid.names')}>
              {view.names.map((entry) => <CommandItem key={entry.name} value={entry.name} onSelect={() => go(entry.name)}>{entry.name}</CommandItem>)}
            </CommandGroup>
          ) : null}
          <CommandGroup heading={t('office.grid.sheetsGroup')}>
            {view.sheets.map((sheet) => <CommandItem key={sheet.name} value={sheet.name} onSelect={() => go(`'${sheet.name}'!A1`)}>{sheet.name}</CommandItem>)}
          </CommandGroup>
        </CommandList>
      </Command>
    </Popover>
  )
}
