import { ArrowUpDownIcon, BaselineIcon, HighlighterIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { Menu } from '@/ui/Menu'
import { Select, Stepper, ToolbarButton, type SelectOption } from '@/ui/kit'
import type { AdapterContext } from '@/ui/editor/adapter'
import { runCommand } from '@/ui/editor/model/run'
import { ColorButton } from '../ColorButton'
import { fontName, fontSize, highlightName, paragraphOf, quickStyles, textColor } from './state'

const FONTS = ['Inter', 'Source Sans 3', 'Liberation Sans', 'Carlito', 'Source Serif 4', 'Liberation Serif', 'Merriweather', 'JetBrains Mono']

const HIGHLIGHTS = [
  { id: 'yellow', hex: '#fef08a' },
  { id: 'brightGreen', hex: '#bbf7d0' },
  { id: 'turquoise', hex: '#a5f3fc' },
  { id: 'pink', hex: '#fbcfe8' },
  { id: 'blue', hex: '#bfdbfe' },
  { id: 'red', hex: '#fecaca' },
  { id: 'gray25', hex: '#e5e7eb' },
] as const

const SPACINGS = [1, 1.15, 1.5, 2] as const

export function StylesControls({ session, readOnly, format }: AdapterContext) {
  const t = useT()
  const options = quickStyles(format).map((style) => ({ value: style.id, label: style.name, text: style.name }))
  const current = paragraphOf(format).style
  const font = fontName(format)
  const fonts: SelectOption<string>[] = (FONTS.includes(font) ? FONTS : [font, ...FONTS]).map((value) => ({ value, label: value, text: value }))
  const currentHighlight = highlightName(format)
  const highlightHex = HIGHLIGHTS.find((entry) => entry.id === currentHighlight)?.hex ?? null
  return (
    <>
      <Select label={t('editor.style')} value={current} options={options.length > 0 ? options : [{ value: current, label: current, text: current }]} width={104} field onChange={(style) => !readOnly && runCommand(session, 'para.style', { style })} />
      <Select label={t('editor.cmd.format.font')} value={font} options={fonts} width={108} field onChange={(name) => !readOnly && runCommand(session, 'format.font', { name })} />
      <Stepper label={t('editor.fontSize')} decreaseLabel={t('editor.fontSize.decrease')} increaseLabel={t('editor.fontSize.increase')} value={fontSize(format)} min={1} max={400} onChange={(size) => !readOnly && runCommand(session, 'format.size', { size })} />
      <ColorButton
        label={t('editor.cmd.format.color')}
        icon={<BaselineIcon className="size-4" />}
        value={textColor(format)}
        disabled={readOnly}
        onPick={(color) => runCommand(session, 'format.color', { color: color ? color.replace(/^#/, '') : 'auto' })}
      />
      <Menu
        trigger={
          <ToolbarButton
            label={t('editor.cmd.format.highlight')}
            menu
            disabled={readOnly}
            icon={
              <span className="relative flex">
                <HighlighterIcon className="size-4" />
                <span className="absolute inset-x-0.5 -bottom-0.5 h-1 rounded-sm border border-border" style={highlightHex ? { backgroundColor: highlightHex } : undefined} />
              </span>
            }
          />
        }
        entries={[
          ...HIGHLIGHTS.map((swatch) => ({
            id: swatch.id,
            label: (
              <span className="flex items-center gap-2">
                <span aria-hidden className="size-3.5 rounded-sm border border-border" style={{ backgroundColor: swatch.hex }} />
                <span>{swatch.id}</span>
              </span>
            ),
            selected: currentHighlight === swatch.id,
            onSelect: () => !readOnly && runCommand(session, 'format.highlight', { color: swatch.id }),
          })),
          { kind: 'separator', id: 'sep' },
          { id: 'none', label: t('office.color.none'), selected: currentHighlight === null, onSelect: () => !readOnly && runCommand(session, 'format.highlight', { color: 'none' }) },
        ]}
      />
      <Menu
        trigger={<ToolbarButton label={t('editor.cmd.para.lineSpacing')} icon={<ArrowUpDownIcon className="size-4" />} menu disabled={readOnly} />}
        entries={SPACINGS.map((value) => ({
          id: String(value),
          label: `${value.toFixed(value === 1.15 ? 2 : 1)}×`,
          onSelect: () => !readOnly && runCommand(session, 'para.lineSpacing', { value }),
        }))}
      />
    </>
  )
}
