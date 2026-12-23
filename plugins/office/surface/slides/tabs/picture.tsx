import { Contrast, Crop, Image, ImageOff, Minimize2, Palette, PenLine, RefreshCcw, RotateCcw, Sparkles, Subtitles, Sun } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Entry, type Tab } from '../../ui/ribbon.ts'
import { around, looks, LookStrip, type Choice } from '../Gallery.tsx'
import type { Model } from '../model.ts'
import { ShapeSheet } from '../Shapes.tsx'
import { arrange } from './common.ts'
import { effectsMenu, lineMenu, sizeGroup, transparency } from './shape.tsx'

const STYLES: readonly (readonly [string, Words])[] = [
  ['simpleFrameWhite', ['Simple frame, white', 'Einfacher Rahmen, weiß']],
  ['beveledMatteWhite', ['Bevelled matte, white', 'Abgeschrägtes Passepartout, weiß']],
  ['metalFrame', ['Metal frame', 'Metallrahmen']],
  ['dropShadowRectangle', ['Drop shadow rectangle', 'Rechteck mit Schlagschatten']],
  ['roundedDiagonalCornerWhite', ['Rounded diagonal corner, white', 'Diagonale Ecken abgerundet, weiß']],
  ['snipDiagonalCornerWhite', ['Snipped diagonal corner, white', 'Diagonale Ecken geschnitten, weiß']],
  ['moderateFrameWhite', ['Moderate frame, white', 'Mittlerer Rahmen, weiß']],
  ['rotatedWhite', ['Rotated, white', 'Gedreht, weiß']],
  ['perspectiveShadowWhite', ['Perspective shadow, white', 'Perspektivischer Schatten, weiß']],
  ['softEdgeRectangle', ['Soft edge rectangle', 'Rechteck mit weichen Kanten']],
  ['doubleFrameBlack', ['Double frame, black', 'Doppelter Rahmen, schwarz']],
  ['thickMatteBlack', ['Thick matte, black', 'Breites Passepartout, schwarz']],
  ['simpleFrameBlack', ['Simple frame, black', 'Einfacher Rahmen, schwarz']],
  ['beveledOvalBlack', ['Bevelled oval, black', 'Abgeschrägte Ellipse, schwarz']],
  ['compoundFrameBlack', ['Compound frame, black', 'Zusammengesetzter Rahmen, schwarz']],
  ['centerShadowRectangle', ['Centre shadow rectangle', 'Rechteck mit zentriertem Schatten']],
  ['softEdgeOval', ['Soft edge oval', 'Ellipse mit weichen Kanten']],
  ['reflectedRoundedRectangle', ['Reflected rounded rectangle', 'Gespiegeltes abgerundetes Rechteck']],
  ['reflectedBevelWhite', ['Reflected bevel, white', 'Gespiegelte Abschrägung, weiß']],
  ['metalRoundedRectangle', ['Metal rounded rectangle', 'Abgerundetes Metallrechteck']],
  ['moderateFrameBlack', ['Moderate frame, black', 'Mittlerer Rahmen, schwarz']],
  ['bevelRectangle', ['Bevel rectangle', 'Abgeschrägtes Rechteck']],
  ['bevelPerspective', ['Bevel perspective', 'Abgeschrägte Perspektive']],
  ['metalOval', ['Metal oval', 'Metallellipse']],
]
const RECOLOURS: readonly (readonly [string, Words])[] = [
  ['none', ['No recolour', 'Keine Neueinfärbung']],
  ['grayscale', ['Greyscale', 'Graustufen']],
  ['sepia', ['Sepia', 'Sepia']],
  ['washout', ['Washout', 'Ausgeblichen']],
  ['bw25', ['Black and white, 25 %', 'Schwarzweiß, 25 %']],
  ['bw50', ['Black and white, 50 %', 'Schwarzweiß, 50 %']],
  ['bw75', ['Black and white, 75 %', 'Schwarzweiß, 75 %']],
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}Dark`, [`Accent ${at}, dark`, `Akzent ${at}, dunkel`]] as const),
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}Light`, [`Accent ${at}, light`, `Akzent ${at}, hell`]] as const),
]
const ARTISTIC: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['artisticBlur', ['Blur', 'Weichzeichnen']],
  ['artisticPencilGrayscale', ['Pencil greyscale', 'Bleistift: Graustufen']],
  ['artisticLineDrawing', ['Line drawing', 'Strichzeichnung']],
  ['artisticFilmGrain', ['Film grain', 'Filmkorn']],
  ['artisticCutout', ['Cutout', 'Ausschneiden']],
  ['artisticGlowEdges', ['Glow edges', 'Leuchtende Ränder']],
  ['artisticPhotocopy', ['Photocopy', 'Fotokopie']],
]
const STEPS = [-0.4, -0.2, 0, 0.2, 0.4]
const RATIOS: readonly (readonly [Words, number])[] = [
  [['Square 1:1', 'Quadrat 1:1'], 1],
  [['Landscape 16:9', 'Querformat 16:9'], 16 / 9],
  [['Landscape 4:3', 'Querformat 4:3'], 4 / 3],
  [['Landscape 3:2', 'Querformat 3:2'], 3 / 2],
  [['Portrait 2:3', 'Hochformat 2:3'], 2 / 3],
  [['Portrait 3:4', 'Hochformat 3:4'], 3 / 4],
]

const named = (model: Model, id: string, key: string, list: readonly (readonly [string, Words])[]): readonly Choice[] => list.map(([value, words]) => ({ key: value, id, params: { [key]: value }, words, area: around(model) }))
const signed = (step: number): string => `${step > 0 ? '+' : ''}${Math.round(step * 100)} %`

const corrections = (model: Model): readonly Choice[] =>
  STEPS.flatMap((contrast) => STEPS.map((brightness) => ({ key: `${contrast}:${brightness}`, id: 'picture.adjust', params: { brightness, contrast }, words: [`Brightness ${signed(brightness)}, contrast ${signed(contrast)}`, `Helligkeit ${signed(brightness)}, Kontrast ${signed(contrast)}`] as const, area: around(model) })))

export const pictureTools = (model: Model): Tab => {
  const crop: Entry[] = [
    { id: 'ui.crop', words: ['Crop…', 'Zuschneiden …'], icon: Crop },
    { heading: ['Crop to shape', 'Auf Form zuschneiden'] },
    { key: 'cropShape', draw: (close) => <ShapeSheet session={model.session} drawing={false} onChoose={(preset, words) => (close(), model.run({ id: 'shape.change', params: { preset }, words }))} /> },
    { heading: ['Aspect ratio', 'Seitenverhältnis'] },
    ...RATIOS.map(([words, ratio]) => ({ id: 'ui.cropRatio', params: { ratio }, words })),
  ]
  return {
    key: 'pictureTools',
    words: ['Picture format', 'Bildformat'],
    context: true,
    groups: [
      {
        key: 'adjust',
        words: ['Adjust', 'Anpassen'],
        icon: Sun,
        blocks: [
          { big: button('picture.removeBackground', ['Remove background', 'Freistellen'], ImageOff) },
          { big: menu('', ['Corrections', 'Korrekturen'], Sun, [{ heading: ['Brightness and contrast', 'Helligkeit und Kontrast'] }, looks({ model, choices: corrections(model), width: 74, columns: 5 }, 'corrections')]) },
          {
            stack: [
              menu('', ['Colour', 'Farbe'], Palette, [looks({ model, choices: named(model, 'picture.recolor', 'preset', RECOLOURS), width: 74, columns: 5 }, 'recolour')]),
              menu('', ['Artistic effects', 'Künstlerische Effekte'], Sparkles, [looks({ model, choices: named(model, 'picture.artisticEffect', 'effect', ARTISTIC), width: 96, columns: 4 }, 'artistic')]),
              transparency('picture.adjust', 'transparency'),
            ],
          },
          { stack: [button('ui.compress', ['Compress pictures', 'Bilder komprimieren'], Minimize2), button('ui.changePicture', ['Change picture', 'Bild ändern'], RefreshCcw), button('picture.reset', ['Reset picture', 'Bild zurücksetzen'], RotateCcw)] },
        ],
      },
      {
        key: 'styles',
        words: ['Picture styles', 'Bildformatvorlagen'],
        icon: Image,
        dialog: { id: 'ui.format', params: { open: true }, words: ['Format picture', 'Grafik formatieren'] },
        blocks: [{ wide: { kind: 'own', key: 'styles', words: ['Picture styles', 'Bildformatvorlagen'], draw: () => <LookStrip model={model} words={['Picture styles', 'Bildformatvorlagen']} choices={named(model, 'picture.style', 'style', STYLES)} width={72} columns={6} /> } }, { stack: [{ ...lineMenu(model), words: ['Picture border', 'Bildrahmen'], icon: PenLine }, { ...effectsMenu(model), words: ['Picture effects', 'Bildeffekte'] }] }],
      },
      { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: Subtitles, blocks: [{ big: button('ui.altText', ['Alt text', 'Alternativtext'], Subtitles) }] },
      arrange,
      { ...sizeGroup(model), icon: Contrast, blocks: [{ big: menu('ui.crop', ['Crop', 'Zuschneiden'], Crop, crop, { main: true }) }, ...sizeGroup(model).blocks] },
    ],
  }
}
