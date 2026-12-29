import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, ChartColumn, ChartNoAxesColumn, FileSpreadsheet, Network, Paintbrush, Plus, RotateCcw, Shapes, Table2, Type, UnfoldHorizontal } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Entry, type Tab } from '../../ui/ribbon.ts'
import { DIAGRAM_GROUPS, DIAGRAMS } from '../diagrams.ts'
import { around, looks, LookStrip, type Choice } from '../Gallery.tsx'
import type { Model } from '../model.ts'
import { chartChoices } from './insert.tsx'
import { arrangeFrame, described } from './common.ts'
import { sizeGroup } from './shape.tsx'

const LEGENDS: readonly (readonly [string | null, Words])[] = [
  [null, ['None', 'Keine']],
  ['r', ['Right', 'Rechts']],
  ['t', ['Top', 'Oben']],
  ['l', ['Left', 'Links']],
  ['b', ['Bottom', 'Unten']],
]
const PALETTES: readonly (readonly [string, Words])[] = [
  ['colorful1', ['Colourful', 'Farbig']],
  ['monochrome1', ['Single colour', 'Einfarbig']],
]

export const chartTools = (model: Model): Tab => {
  const chart = model.state.status.shape?.data.kind
  const add: readonly Entry[] = [
    { id: 'ui.chartTitle', words: ['Chart title', 'Diagrammtitel'], icon: Type },
    { id: 'chart.options', params: { title: null }, words: ['No title', 'Kein Titel'] },
    { heading: ['Legend', 'Legende'] },
    ...LEGENDS.map(([legend, words]) => ({ id: 'chart.options', params: { legend }, words, on: () => (chart?.legend ?? null) === legend })),
    { line: true },
    { id: 'chart.options', params: { dataLabels: chart?.dataLabels !== true }, words: ['Data labels', 'Datenbeschriftungen'], on: () => chart?.dataLabels === true },
    { id: 'chart.options', params: { gridlines: chart?.gridlines !== true }, words: ['Gridlines', 'Gitternetzlinien'], on: () => chart?.gridlines === true },
  ]
  return {
    key: 'chartTools',
    words: ['Chart design', 'Diagrammentwurf'],
    context: true,
    groups: [
      { key: 'layouts', words: ['Chart layouts', 'Diagrammlayouts'], icon: ChartColumn, blocks: [{ big: menu('', ['Add chart element', 'Diagrammelement hinzufügen'], Plus, add) }] },
      {
        key: 'styles',
        words: ['Chart styles', 'Diagrammformatvorlagen'],
        icon: Paintbrush,
        blocks: [{ big: menu('', ['Change colours', 'Farben ändern'], Paintbrush, [looks({ model, width: 120, columns: 2, choices: PALETTES.map(([palette, words]) => ({ key: palette, id: 'chart.options', params: { palette }, words, on: chart?.palette === palette, area: around(model), named: true })) }, 'palettes')]) }],
      },
      { key: 'data', words: ['Data', 'Daten'], icon: Table2, blocks: [{ big: button('ui.chartData', ['Edit data', 'Daten bearbeiten'], FileSpreadsheet) }, { big: button('ui.swapData', ['Switch row and column', 'Zeile und Spalte tauschen'], UnfoldHorizontal) }] },
      { key: 'type', words: ['Type', 'Typ'], icon: ChartNoAxesColumn, blocks: [{ big: menu('', ['Change chart type', 'Diagrammtyp ändern'], ChartNoAxesColumn, [looks({ model, choices: chartChoices(model, 'chart.type'), width: 84, columns: 4 }, 'types')]) }] },
      described,
      arrangeFrame,
      sizeGroup(model),
    ],
  }
}

const STYLES: readonly (readonly [string, Words])[] = [
  ['flat', ['Simple fill', 'Einfache Füllung']],
  ['subtle', ['Subtle effect', 'Dezenter Effekt']],
  ['intense', ['Intense effect', 'Intensiver Effekt']],
  ['outline', ['White outline', 'Weiße Kontur']],
  ['polished', ['Polished', 'Poliert']],
  ['inset', ['Inset', 'Eingelassen']],
  ['cartoon', ['Cartoon', 'Cartoon']],
  ['powder', ['Powder', 'Matt']],
  ['brick', ['Brick', 'Klötze']],
]
const COLOURS: readonly (readonly [string, Words])[] = [
  ['colorful', ['Colourful', 'Farbig']],
  ['range23', ['Accents 2 to 3', 'Akzente 2 bis 3']],
  ['range34', ['Accents 3 to 4', 'Akzente 3 bis 4']],
  ['range45', ['Accents 4 to 5', 'Akzente 4 bis 5']],
  ['range56', ['Accents 5 to 6', 'Akzente 5 bis 6']],
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}`, [`Accent ${at}`, `Akzent ${at}`]] as const),
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}Grad`, [`Accent ${at}, gradient`, `Akzent ${at}, Verlauf`]] as const),
]

const layouts = (model: Model): readonly Choice[] => {
  const now = model.state.status.diagram?.kind
  return DIAGRAMS.map(({ kind, words, group }, at) => ({ key: kind, id: 'smartArt.layout', params: { kind }, words, on: now === kind, area: around(model, model.state.status.diagram?.place), heading: DIAGRAMS[at - 1]?.group === group ? undefined : DIAGRAM_GROUPS[group] }))
}

const paints = (model: Model, id: string, key: 'style' | 'colors', usual: string, list: readonly (readonly [string, Words])[]): readonly Choice[] => {
  const now = model.state.status.diagram?.[key] || usual
  return list.map(([value, words]) => ({ key: value, id, params: { [key]: value }, words, on: now === value, area: around(model, model.state.status.diagram?.place) }))
}

export const diagramTools = (model: Model): Tab => ({
  key: 'diagramTools',
  words: ['Diagram design', 'Diagrammgrafik'],
  context: true,
  groups: [
    {
      key: 'create',
      words: ['Create graphic', 'Grafik erstellen'],
      icon: Network,
      blocks: [
        {
          stack: [
            menu('ui.addPoint', ['Add shape', 'Form hinzufügen'], Plus, [
              { id: 'ui.addPoint', params: { position: 'after' }, words: ['Add shape after', 'Form danach hinzufügen'] },
              { id: 'ui.addPoint', params: { position: 'before' }, words: ['Add shape before', 'Form davor hinzufügen'] },
              { id: 'ui.addPoint', params: { position: 'below' }, words: ['Add shape below', 'Form darunter hinzufügen'] },
              { id: 'ui.addPoint', params: { position: 'above' }, words: ['Add shape above', 'Form darüber hinzufügen'] },
            ], { main: true }),
            button('ui.diagramText', ['Text pane', 'Textbereich'], Type),
          ],
        },
        { stack: [button('ui.promote', ['Promote', 'Höher stufen'], ArrowLeft), button('ui.demote', ['Demote', 'Tiefer stufen'], ArrowRight)] },
        { stack: [button('ui.pointUp', ['Move up', 'Nach oben'], ArrowUp), button('ui.pointDown', ['Move down', 'Nach unten'], ArrowDown)] },
      ],
    },
    { key: 'layouts', words: ['Layouts', 'Layouts'], icon: Network, blocks: [{ wide: { kind: 'own', key: 'layouts', words: ['Layouts', 'Layouts'], draw: () => <LookStrip model={model} words={['Layouts', 'Layouts']} choices={layouts(model)} width={86} columns={5} /> } }] },
    {
      key: 'styles',
      words: ['Styles', 'Formatvorlagen'],
      icon: Paintbrush,
      blocks: [
        { big: menu('', ['Change colours', 'Farben ändern'], Paintbrush, [looks({ model, width: 86, columns: 5, choices: paints(model, 'smartArt.colors', 'colors', 'colorful', COLOURS) }, 'colours')]) },
        { big: menu('', ['Styles', 'Formatvorlagen'], Shapes, [looks({ model, width: 104, columns: 3, choices: paints(model, 'smartArt.style', 'style', 'flat', STYLES) }, 'styles')]) },
      ],
    },
    { key: 'reset', words: ['Reset', 'Zurücksetzen'], icon: RotateCcw, blocks: [{ big: button('ui.resetDiagram', ['Reset graphic', 'Grafik zurücksetzen'], RotateCcw) }, { stack: [button('smartArt.toText', ['Convert to text', 'In Text konvertieren'], Type), button('smartArt.toShapes', ['Convert to shapes', 'In Formen konvertieren'], Shapes)] }] },
    described,
    arrangeFrame,
    sizeGroup(model),
  ],
})
