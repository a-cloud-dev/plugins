import { useState } from 'react'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { InlineInput, ToolbarButton } from '@/ui/kit'
import { ToolbarDivider } from '@/ui/ToolbarDivider'
import { ColorTool } from './ColorTool'
import { OfficeIcon } from '../icons/OfficeIcon'
import { useRovingProps } from './RovingContext'
import type { ToolItem, ToolOption } from './types'

const GLYPH = 18

function entriesOf(options: readonly ToolOption[]): MenuEntry[] {
  return options.map((option) => ({
    id: option.id,
    label: option.label,
    icon: option.icon ? <OfficeIcon name={option.icon} size={GLYPH} /> : undefined,
    checked: option.selected ? true : undefined,
    onSelect: option.onSelect,
  }))
}

function Press({ item }: { item: Extract<ToolItem, { kind: 'button' }> }) {
  const roving = useRovingProps(item.id)
  return <ToolbarButton {...roving} icon={<OfficeIcon name={item.icon} size={GLYPH} />} label={item.label} shortcut={item.hint} pressed={item.active} disabled={item.disabled} onClick={item.onPress} />
}

function Dropdown({ item }: { item: Extract<ToolItem, { kind: 'dropdown' }> }) {
  const roving = useRovingProps(item.id)
  return <Menu restoreFocus={false} trigger={<ToolbarButton {...roving} icon={<OfficeIcon name={item.icon} size={GLYPH} />} label={item.label} menu disabled={item.disabled} />} entries={entriesOf(item.options)} />
}

function Select({ item }: { item: Extract<ToolItem, { kind: 'select' }> }) {
  const roving = useRovingProps(item.id)
  return <Menu restoreFocus={false} trigger={<ToolbarButton {...roving} label={item.label} text={item.value} menu width={item.width} disabled={item.disabled} />} entries={entriesOf(item.options)} />
}

function Stepper({ item }: { item: Extract<ToolItem, { kind: 'stepper' }> }) {
  const roving = useRovingProps(item.id)
  const [draft, setDraft] = useState<string | null>(null)
  const clamp = (value: number) => Math.min(item.max, Math.max(item.min, value))
  const commit = () => {
    const parsed = Number.parseFloat((draft ?? '').replace(',', '.'))
    setDraft(null)
    if (Number.isFinite(parsed)) item.onChange(clamp(parsed))
  }
  return (
    <div role="group" aria-label={item.label} className="flex items-center justify-center gap-0.5">
      <ToolbarButton tabIndex={-1} icon={<OfficeIcon name="remove" size={GLYPH} />} label={`${item.label} −`} onClick={() => item.onChange(clamp(item.value - 1))} />
      <InlineInput value={draft ?? String(item.value)} label={item.label} variant="outlined" width={56} height={28} align="center"
        onChange={(event) => setDraft(event.target.value)} onBlur={commit} selectOnFocus
        onKeyDown={(event) => { if (event.key === 'Enter') commit() }}
        inputProps={{ inputMode: 'decimal', ...roving }} />
      <ToolbarButton tabIndex={-1} icon={<OfficeIcon name="add" size={GLYPH} />} label={`${item.label} +`} onClick={() => item.onChange(clamp(item.value + 1))} />
    </div>
  )
}

function TextTool({ item }: { item: Extract<ToolItem, { kind: 'text' }> }) {
  const roving = useRovingProps(item.id)
  return <ToolbarButton {...roving} label={item.label} text={item.label} disabled={item.disabled} onClick={item.onPress} />
}

export function ToolItemView({ item }: { item: ToolItem }) {
  switch (item.kind) {
    case 'divider':
      return <ToolbarDivider />
    case 'button':
      return <Press item={item} />
    case 'dropdown':
      return <Dropdown item={item} />
    case 'select':
      return <Select item={item} />
    case 'stepper':
      return <Stepper item={item} />
    case 'color':
      return <ColorTool item={item} />
    case 'custom':
      return <>{item.render()}</>
    case 'text':
      return <TextTool item={item} />
  }
}
