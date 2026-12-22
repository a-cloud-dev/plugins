import { ArrowDownAZIcon, ArrowUpAZIcon, BaselineIcon, BetweenHorizontalStartIcon, BetweenVerticalStartIcon, Columns3Icon, FilterIcon, PaintBucketIcon, Rows3Icon, SigmaIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { Select, ToolbarButton, type SelectOption } from '@/ui/kit'
import type { AdapterContext } from '@/ui/editor/adapter'
import { recordOf } from '@/ui/editor/model/formatState'
import { runCommand } from '@/ui/editor/model/run'
import { ColorButton } from '../ColorButton'
import { NumberFormat } from './NumberFormat'

const FONTS = ['Calibri', 'Arial', 'Liberation Sans', 'Liberation Serif', 'Times New Roman', 'Courier New', 'Verdana']

const CELLS = [
  { id: 'home.insertRows', label: 'office.grid.insertRows', icon: BetweenHorizontalStartIcon },
  { id: 'home.insertColumns', label: 'office.grid.insertColumns', icon: BetweenVerticalStartIcon },
  { id: 'home.deleteRows', label: 'office.grid.deleteRows', icon: Rows3Icon },
  { id: 'home.deleteColumns', label: 'office.grid.deleteColumns', icon: Columns3Icon },
] as const

const SIZES = [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 36]

function hex(color: unknown): string | null {
  if (typeof color === 'string') return color.startsWith('#') ? color : null
  const rgb = recordOf(color).Rgb
  return typeof rgb === 'number' ? `#${rgb.toString(16).padStart(6, '0')}` : null
}

export function HomeControls(context: AdapterContext) {
  const { session, readOnly, format } = context
  const t = useT()
  const style = recordOf(recordOf(format.cell).style)
  const font = recordOf(style.font)
  const name = typeof font.name === 'string' ? font.name : 'Calibri'
  const size = typeof font.size === 'number' ? Math.round(font.size) : 11
  const fonts: SelectOption<string>[] = (FONTS.includes(name) ? FONTS : [name, ...FONTS]).map((value) => ({ value, label: value }))
  const sizes: SelectOption<string>[] = (SIZES.includes(size) ? SIZES : [size, ...SIZES]).map((value) => ({ value: String(value), label: String(value) }))
  const run = (id: string, params: Record<string, unknown>) => void runCommand(session, id, params)
  const fill = recordOf(style.fill)
  return (
    <>
      <Select label={t('office.grid.fontName')} value={name} options={fonts} width={120} onChange={(value) => !readOnly && run('home.fontName', { name: value })} />
      <Select label={t('office.grid.fontSize')} value={String(size)} options={sizes} width={64} onChange={(value) => !readOnly && run('home.fontSize', { size: Number(value) })} />
      <ColorButton label={t('office.grid.fontColor')} icon={<BaselineIcon className="size-4" />} value={hex(font.color)} disabled={readOnly} onPick={(color) => run('home.fontColor', { color: color ?? 'auto' })} />
      <ColorButton label={t('office.grid.fillColor')} icon={<PaintBucketIcon className="size-4" />} value={hex(fill.fg)} disabled={readOnly} onPick={(color) => run('home.fillColor', { color: color ?? 'none' })} />
      <NumberFormat {...context} />
      <ToolbarButton label={t('office.grid.autoSum')} icon={<SigmaIcon className="size-4" />} disabled={readOnly} onClick={() => run('formulas.autoSum', {})} />
      <ToolbarButton label={t('office.grid.sortAscending')} icon={<ArrowDownAZIcon className="size-4" />} disabled={readOnly} onClick={() => run('data.sortAscending', {})} />
      <ToolbarButton label={t('office.grid.sortDescending')} icon={<ArrowUpAZIcon className="size-4" />} disabled={readOnly} onClick={() => run('data.sortDescending', {})} />
      <ToolbarButton label={t('office.grid.filterData')} icon={<FilterIcon className="size-4" />} disabled={readOnly} onClick={() => run('data.filter', {})} />
      {CELLS.map(({ id, label, icon: Icon }) => (
        <ToolbarButton key={id} label={t(label)} icon={<Icon className="size-4" />} disabled={readOnly} onClick={() => run(id, {})} data-testid={id} />
      ))}
    </>
  )
}
