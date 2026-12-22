import { useState } from 'react'
import { ArrowLeftIcon, ArrowRightIcon, PaletteIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react'
import { useT } from '@/i18n'
import { ColorPicker, ToolbarButton } from '@/ui/kit'
import { ContextMenu, type MenuEntry } from '@/ui/Menu'
import { PlainInput } from '@/ui/Fields'
import { Tabs, TabsList, TabsTrigger } from '@/ui/PanelTabs'
import type { EngineSession } from '@/ui/editor/engine/session'
import { runCommand } from '@/ui/editor/model/run'
import type { GridView } from './types'

type Props = { session: EngineSession; view: GridView; readOnly: boolean }

export function SheetTabs({ session, view, readOnly }: Props) {
  const t = useT()
  const [renaming, setRenaming] = useState<number | null>(null)
  const [name, setName] = useState('')
  const run = (id: string, params: Record<string, unknown>) => void runCommand(session, id, params)
  const begin = (index: number, current: string) => {
    setName(current)
    setRenaming(index)
  }
  const entries = (index: number, current: string, color: string | null): MenuEntry[] => [
    { id: 'rename', label: t('office.grid.rename'), icon: PencilIcon, disabled: readOnly, onSelect: () => begin(index, current) },
    {
      id: 'color',
      label: t('office.grid.tabColor'),
      icon: PaletteIcon,
      disabled: readOnly,
      submenu: [{ kind: 'node', id: 'picker', node: <ColorPicker value={color} resetLabel={t('office.grid.noColor')} documentLabel={t('office.color.document')} customLabel={t('office.color.custom')} addLabel={t('office.color.add')} onPick={(next) => run('sheet.tabColor', { sheet: index, color: next ?? 'none' })} /> }],
    },
    { kind: 'separator', id: 'moves' },
    { id: 'left', label: t('office.grid.moveLeft'), icon: ArrowLeftIcon, disabled: readOnly || index === 0, onSelect: () => run('sheet.move', { sheet: index, to: index - 1 }) },
    { id: 'right', label: t('office.grid.moveRight'), icon: ArrowRightIcon, disabled: readOnly || index >= view.sheets.length - 1, onSelect: () => run('sheet.move', { sheet: index, to: index + 1 }) },
    { kind: 'separator', id: 'end' },
    { id: 'delete', label: t('office.grid.delete'), icon: Trash2Icon, danger: true, disabled: readOnly || view.sheets.length < 2, onSelect: () => run('home.deleteSheet', { sheet: index }) },
  ]
  return (
    <div data-testid="sheet-tabs" className="flex h-dense shrink-0 items-center gap-1 border-t border-border bg-sidebar px-2">
      <Tabs value={String(view.sheet)} onValueChange={(value) => run('sheet.activate', { sheet: Number(value) })} className="min-w-0 flex-1">
        <TabsList aria-label={t('office.grid.sheets')} className="h-dense">
          {view.sheets.map((sheet, index) =>
            !sheet.visible ? null : renaming === index ? (
              <PlainInput
                key={index}
                autoFocus
                aria-label={t('office.grid.renameSheet')}
                className="my-auto h-6 w-28 px-1 text-sm"
                value={name}
                onChange={(event) => setName(event.target.value)}
                onBlur={() => setRenaming(null)}
                onKeyDown={(event) => {
                  if (event.key === 'Escape') setRenaming(null)
                  if (event.key === 'Enter' && name.trim()) {
                    run('sheet.rename', { sheet: index, name: name.trim() })
                    setRenaming(null)
                  }
                }}
              />
            ) : (
              <ContextMenu key={index} entries={entries(index, sheet.name, sheet.tabColor)}>
                <TabsTrigger value={String(index)} data-testid={`sheet-tab-${index}`} className="h-dense data-[state=active]:bg-background" onDoubleClick={() => !readOnly && begin(index, sheet.name)}>
                  {sheet.tabColor ? <span aria-hidden className="mr-1.5 size-2 rounded-sm" style={{ backgroundColor: sheet.tabColor }} /> : null}
                  {sheet.name}
                </TabsTrigger>
              </ContextMenu>
            ),
          )}
        </TabsList>
      </Tabs>
      <ToolbarButton label={t('office.grid.addSheet')} icon={<PlusIcon className="size-4" />} disabled={readOnly} onClick={() => run('home.insertSheet', {})} />
    </div>
  )
}
