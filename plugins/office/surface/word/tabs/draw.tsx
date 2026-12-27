import { Eraser, EyeOff, Highlighter, Lasso, MousePointer2, Palette as PaletteIcon, Pencil, PenLine, Rows3, Shapes, Trash2, type LucideIcon } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Palette } from '../../ui/Colours.tsx'
import { button, menu, type Tab } from '../../ui/ribbon.ts'
import { isPen, type InkTool } from '../ink.ts'
import type { Model } from '../model.ts'

const PENS: readonly (readonly [InkTool, Words, LucideIcon])[] = [
  ['pen', ['Pen', 'Stift'], PenLine],
  ['pencil', ['Pencil', 'Bleistift'], Pencil],
  ['highlighter', ['Highlighter', 'Textmarker'], Highlighter],
]
const WIDTHS = [0.5, 1, 1.5, 2.25, 3, 4.5, 6, 10, 14, 20]

export const draw = (model: Model): Tab => {
  const { ink } = model.frame
  const pen = isPen(ink.tool) ? ink.pens[ink.tool] : null
  const tool = (name: InkTool, words: Words, icon: LucideIcon) => button('ui.ink', words, icon, { params: { tool: name }, on: () => ink.tool === name })
  return {
    key: 'draw',
    words: ['Draw', 'Zeichnen'],
    groups: [
      {
        key: 'tools',
        words: ['Drawing tools', 'Zeichentools'],
        icon: MousePointer2,
        blocks: [
          { big: button('ui.ink', ['Select', 'Auswählen'], MousePointer2, { on: () => ink.tool === null }) },
          { big: tool('lasso', ['Lasso select', 'Lassoauswahl'], Lasso) },
          { big: tool('eraser', ['Eraser', 'Radierer'], Eraser) },
          ...(ink.looped ? [{ big: button('ui.inkDelete', ['Delete selection', 'Auswahl löschen'], Trash2) }] : []),
        ],
      },
      {
        key: 'pens',
        words: ['Pens', 'Stifte'],
        icon: PenLine,
        blocks: [
          ...PENS.map(([name, words, icon]) => ({ big: tool(name, words, icon) })),
          {
            stack: [
              menu('', ['Colour', 'Farbe'], PaletteIcon, [{ key: 'colour', draw: (close) => <Palette value={pen?.color ?? null} onChoose={(color) => (close(), color && model.run({ id: 'ui.inkLook', params: { color }, words: ['Colour', 'Farbe'] }))} /> }]),
              menu('', ['Thickness', 'Stärke'], Rows3, WIDTHS.map((width) => ({ id: 'ui.inkLook', params: { width }, words: [`${width} pt`, `${String(width).replace('.', ',')} pt`] as const, on: () => pen?.width === width }))),
            ],
          },
        ],
      },
      { key: 'convert', words: ['Convert', 'Konvertieren'], icon: Shapes, blocks: [{ big: button('ui.inkShapes', ['Ink to shape', 'Freihand in Form'], Shapes, { on: () => ink.shapes }) }] },
      { key: 'show', words: ['Ink', 'Freihand'], icon: EyeOff, blocks: [{ big: button('review.hideInk', ['Hide ink', 'Freihand ausblenden'], EyeOff, { on: () => model.state.status.inkHidden }) }] },
    ],
  }
}
