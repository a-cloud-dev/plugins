import { Blend, CaseUpper, Layers, Merge, PaintBucket, PenLine, Shapes, Spline, SquareDashed, SquarePen, Subtitles, Type } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import { button, menu, type Control, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { deckColour } from '../colours.tsx'
import { around, looks, LookStrip, type Choice } from '../Gallery.tsx'
import type { Model } from '../model.ts'
import { ShapeSheet } from '../Shapes.tsx'
import { arrange } from './common.ts'
import { shapesMenu } from './home.tsx'

const ROWS: readonly Words[] = [
  ['Coloured outline', 'Farbige Kontur'],
  ['Coloured fill', 'Farbige Füllung'],
  ['Light outline, coloured fill', 'Helle Kontur, farbige Füllung'],
  ['Subtle effect', 'Dezenter Effekt'],
  ['Moderate effect', 'Mittlerer Effekt'],
  ['Intense effect', 'Intensiver Effekt'],
]

export const styleChoices = (model: Model): readonly Choice[] =>
  Array.from({ length: 42 }, (_, index) => {
    const row = ROWS[Math.floor(index / 7)] ?? ['Style', 'Vorlage']
    const colour: Words = index % 7 === 0 ? ['dark', 'dunkel'] : [`accent ${index % 7}`, `Akzent ${index % 7}`]
    return { key: String(index), id: 'shape.quickStyle', params: { index }, words: [`${row[0]}, ${colour[0]}`, `${row[1]}, ${colour[1]}`], area: around(model) }
  })

const GRADIENTS: readonly (readonly [Words, object])[] = [
  [['Linear, downwards', 'Linear nach unten'], { kind: 'linear', angle: 90 }],
  [['Linear, to the right', 'Linear nach rechts'], { kind: 'linear', angle: 0 }],
  [['Linear, diagonal', 'Linear diagonal'], { kind: 'linear', angle: 45 }],
  [['From the centre', 'Von der Mitte'], { kind: 'radial' }],
]

const STOPS = [[0, { scheme: 'accent1', lumMod: 40, lumOff: 60 }], [1, 'accent1']]

export const fillMenu = (model: Model): Control =>
  menu('', ['Fill', 'Fülleffekt'], PaintBucket, [
    deckColour(model, 'shape.fill', ['Fill', 'Fülleffekt'], { words: ['No fill', 'Keine Füllung'], params: { none: true } }),
    { line: true },
    { id: 'ui.fillPicture', words: ['Picture…', 'Bild …'] },
    { heading: ['Gradient', 'Farbverlauf'] },
    ...GRADIENTS.map(([words, more]) => ({ id: 'shape.fill', params: { gradient: { stops: STOPS, ...more } }, words })),
    { line: true },
    { id: 'ui.format', params: { open: true }, words: ['More fill options…', 'Weitere Fülloptionen …'] },
  ])

export const DASHES: readonly (readonly [string, Words])[] = [
  ['solid', ['Solid', 'Durchgezogen']],
  ['sysDot', ['Round dot', 'Runde Punkte']],
  ['sysDash', ['Square dot', 'Quadratische Punkte']],
  ['dash', ['Dash', 'Strich']],
  ['dashDot', ['Dash dot', 'Strich-Punkt']],
  ['lgDash', ['Long dash', 'Langer Strich']],
]
const ARROWS: readonly (readonly [Words, object])[] = [
  [['No arrow', 'Kein Pfeil'], { head: 'none', tail: 'none' }],
  [['Arrow at the end', 'Pfeil am Ende'], { head: 'none', tail: 'triangle' }],
  [['Arrow at the start', 'Pfeil am Anfang'], { head: 'triangle', tail: 'none' }],
  [['Arrow on both ends', 'Pfeil an beiden Enden'], { head: 'triangle', tail: 'triangle' }],
]
const WIDTHS = [0.25, 0.5, 0.75, 1, 1.5, 2.25, 3, 4.5, 6]
const points = (width: number): Words => [`${width} pt`, `${String(width).replace('.', ',')} pt`]

export const lineMenu = (model: Model): Control =>
  menu('', ['Outline', 'Formkontur'], PenLine, [
    deckColour(model, 'shape.line', ['Outline', 'Formkontur'], { words: ['No outline', 'Keine Kontur'], params: { none: true } }),
    { heading: ['Weight', 'Stärke'] },
    ...WIDTHS.map((width) => ({ id: 'shape.line', params: { width }, words: points(width), on: () => model.state.status.shape?.data.line?.width === width })),
    { heading: ['Dashes', 'Striche'] },
    ...DASHES.map(([dash, words]) => ({ id: 'shape.line', params: { dash }, words })),
    { heading: ['Arrows', 'Pfeile'] },
    ...ARROWS.map(([words, params]) => ({ id: 'shape.line', params: { ...params }, words })),
  ])

const effect = (words: Words, params: object): Entry => ({ id: 'shape.effects', params: { ...params }, words })

export const effectsMenu = (model: Model): Control =>
  menu('', ['Effects', 'Formeffekte'], Layers, [
    effect(['No effects', 'Keine Effekte'], { reset: true }),
    { heading: ['Shadow', 'Schatten'] },
    effect(['Outer', 'Außen'], { shadow: 'outer' }),
    effect(['Inner', 'Innen'], { shadow: 'inner' }),
    effect(['Perspective', 'Perspektivisch'], { shadow: 'perspective' }),
    { heading: ['Reflection', 'Spiegelung'] },
    effect(['Tight', 'Eng'], { reflection: 'tight' }),
    effect(['Half', 'Halb'], { reflection: 'half' }),
    effect(['Full', 'Vollständig'], { reflection: 'full' }),
    { heading: ['Glow and edges', 'Leuchten und Kanten'] },
    ...[5, 11, 18].map((radius) => effect([`Glow, ${radius} pt`, `Leuchten, ${radius} pt`], { glow: { color: 'accent1', radius } })),
    ...[2.5, 10, 25].map((softEdges) => effect([`Soft edges, ${softEdges} pt`, `Weiche Kanten, ${String(softEdges).replace('.', ',')} pt`], { softEdges })),
    effect(['Bevel', 'Abschrägung'], { bevel: 'circle' }),
    { line: true },
    { id: 'ui.format', params: { open: true }, words: ['More effects…', 'Weitere Effekte …'] },
  ])

const WARPS: readonly (readonly [string, Words])[] = [
  ['none', ['No transform', 'Keine Transformation']],
  ['textArchUp', ['Arch up', 'Bogen nach oben']],
  ['textArchDown', ['Arch down', 'Bogen nach unten']],
  ['textCircle', ['Circle', 'Kreis']],
  ['textWave1', ['Wave', 'Welle']],
  ['textInflate', ['Inflate', 'Aufgeblasen']],
  ['textDeflate', ['Deflate', 'Eingedrückt']],
  ['textChevron', ['Chevron up', 'Chevron nach oben']],
  ['textTriangle', ['Triangle', 'Dreieck']],
  ['textSlantUp', ['Slant up', 'Schräg nach oben']],
  ['textFadeUp', ['Fade up', 'Nach oben verjüngt']],
  ['textCurveUp', ['Curve up', 'Kurve nach oben']],
]

const size = (model: Model): Group => {
  const { shape } = model.state.status
  const side = (key: 'w' | 'h', words: Words): Control => ({ kind: 'own', key, words, draw: () => <Amount words={words} value={shape?.place[key] ?? 0} unit="length" step={0.25} least={1} id="shape.resize" onChoose={(value) => model.run({ id: 'shape.resize', params: { [key]: value }, words })} /> })
  return { key: 'size', words: ['Size', 'Größe'], icon: SquareDashed, dialog: { id: 'ui.sizePosition', words: ['Size and position…', 'Größe und Position …'] }, blocks: [{ stack: [side('h', ['Height', 'Höhe']), side('w', ['Width', 'Breite'])] }] }
}

export { size as sizeGroup }

const MERGES: readonly (readonly [string, Words])[] = [
  ['union', ['Union', 'Vereinigung']],
  ['combine', ['Combine', 'Kombinieren']],
  ['fragment', ['Fragment', 'In Einzelmengen zerlegen']],
  ['intersect', ['Intersect', 'Schnittmenge bilden']],
  ['subtract', ['Subtract', 'Subtrahieren']],
]

const wordArt = (model: Model): Group => ({
  key: 'wordArt',
  words: ['Text styles', 'Textformate'],
  icon: CaseUpper,
  blocks: [
    {
      stack: [
        menu('', ['Text fill', 'Textfüllung'], Type, [deckColour(model, 'format.color', ['Text fill', 'Textfüllung'])]),
        menu('', ['Text outline', 'Textkontur'], PenLine, [deckColour(model, 'format.textOutline', ['Text outline', 'Textkontur'], { words: ['No outline', 'Keine Kontur'], params: {} }, { width: 1 })]),
        menu('', ['Text effects', 'Texteffekte'], Spline, [
          { id: 'format.textShadow', words: ['Shadow', 'Schatten'] },
          { heading: ['Transform', 'Transformieren'] },
          looks({ model, width: 84, columns: 4, choices: WARPS.map(([preset, words]) => ({ key: preset, id: 'format.textWarp', params: { preset }, words, area: around(model) })) }, 'warp'),
        ]),
      ],
    },
  ],
})

export const shapeTools = (model: Model): Tab => ({
  key: 'shapeTools',
  words: ['Shape format', 'Formformat'],
  context: true,
  groups: [
    {
      key: 'insert',
      words: ['Insert shapes', 'Formen einfügen'],
      icon: Shapes,
      blocks: [
        { big: shapesMenu(model) },
        {
          stack: [
            menu('', ['Edit shape', 'Form bearbeiten'], SquarePen, [
              { heading: ['Change shape', 'Form ändern'] },
              { key: 'change', draw: (close) => <ShapeSheet session={model.session} drawing={false} onChoose={(preset, words) => (close(), model.run({ id: 'shape.change', params: { preset }, words }))} /> },
              { line: true },
              { id: 'shape.editPoints', words: ['Edit points', 'Punkte bearbeiten'], icon: Spline },
            ]),
            button('ui.textBox', ['Text box', 'Textfeld'], Type),
            menu('shape.merge', ['Merge shapes', 'Formen zusammenführen'], Merge, MERGES.map(([op, words]) => ({ id: 'shape.merge', params: { op }, words }))),
          ],
        },
      ],
    },
    {
      key: 'styles',
      words: ['Shape styles', 'Formenarten'],
      icon: PaintBucket,
      dialog: { id: 'ui.format', params: { open: true }, words: ['Format shape', 'Form formatieren'] },
      blocks: [{ wide: { kind: 'own', key: 'styles', words: ['Shape styles', 'Formenarten'], draw: () => <LookStrip model={model} words={['Shape styles', 'Formenarten']} choices={styleChoices(model)} quick={styleChoices(model).slice(7, 14)} width={72} columns={7} /> } }, { stack: [fillMenu(model), lineMenu(model), effectsMenu(model)] }],
    },
    wordArt(model),
    { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: Subtitles, blocks: [{ big: button('ui.altText', ['Alt text', 'Alternativtext'], Subtitles) }] },
    { ...arrange, key: 'arrange' },
    size(model),
  ],
})

export const transparency = (id: string, key: string): Control => menu('', ['Transparency', 'Transparenz'], Blend, [0, 15, 30, 50, 65, 80, 95].map((percent) => ({ id, params: { [key]: percent / 100 }, words: [`${percent} %`, `${percent} %`] as const })))
