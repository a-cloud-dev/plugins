import { Brush, Columns2, FileUp, ImageIcon, Lightbulb, Palette, Shapes, Type } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Entry, type Tab } from '../../ui/ribbon.ts'
import { looks, LookStrip, type Choice } from '../Gallery.tsx'
import type { Model, Designs } from '../model.ts'
import { themeWords } from '../names/layouts.ts'

const Swatches = ({ colours }: { colours: readonly string[] }) => (
  <span className="hues">
    {colours.slice(4, 10).map((colour, at) => (
      <i key={at} style={{ background: colour }} />
    ))}
  </span>
)

const FontPair = ({ major, minor }: { major: string; minor: string }) => (
  <span className="pair">
    <b style={{ fontFamily: `"${major}"` }}>{major}</b>
    <span style={{ fontFamily: `"${minor}"` }}>{minor}</span>
  </span>
)

export const SIZES: readonly (readonly [string, Words])[] = [
  ['widescreen', ['Widescreen (16:9)', 'Breitbild (16:9)']],
  ['standard', ['Standard (4:3)', 'Standard (4:3)']],
]

const themeChoices = ({ themes }: Designs): readonly Choice[] => themes.map(({ name }) => ({ key: name, id: 'design.theme', params: { name }, words: themeWords(name), named: true }))

const variants = (model: Model): readonly Choice[] =>
  (model.designs?.variants ?? []).map((_, index) => ({ key: String(index), id: 'design.variant', params: { index }, words: [`Variant ${index + 1}`, `Variante ${index + 1}`] as const, on: model.designs?.variant === index }))

const customise = (designs: Designs | null): readonly Entry[] => [
  { id: 'ui.colours', words: ['Customise colours…', 'Farben anpassen …'], icon: Palette },
  { id: 'ui.themeFonts', words: ['Customise fonts…', 'Schriftarten anpassen …'], icon: Type },
  { heading: ['Effects', 'Effekte'] },
  ...(designs?.effectSchemes ?? []).map((name) => ({ id: 'design.effects', params: { name }, words: themeWords(name) })),
]

export const design = (model: Model): Tab => {
  const { designs } = model
  const colours: readonly Entry[] = [
    ...(designs?.colorSchemes ?? []).map((name): Entry => ({ id: 'design.colors', params: { name }, words: themeWords(name), picture: <Swatches colours={designs?.themes.find((theme) => theme.name === name)?.colors ?? []} /> })),
    { line: true },
    { id: 'ui.colours', words: ['Customise colours…', 'Farben anpassen …'] },
  ]
  const fonts: readonly Entry[] = [
    ...(designs?.fontSchemes ?? []).map(({ name, major, minor }): Entry => ({ id: 'design.fonts', params: { name }, words: themeWords(name), picture: <FontPair major={major} minor={minor} /> })),
    { line: true },
    { id: 'ui.themeFonts', words: ['Customise fonts…', 'Schriftarten anpassen …'] },
  ]
  return {
    key: 'design',
    words: ['Design', 'Entwurf'],
    groups: [
      {
        key: 'themes',
        words: ['Themes', 'Designs'],
        icon: Brush,
        blocks: [{ wide: { kind: 'own', key: 'themes', words: ['Themes', 'Designs'], draw: () => <LookStrip model={model} words={['Themes', 'Designs']} choices={designs ? themeChoices(designs) : []} width={88} columns={5} /> } }, { stack: [button('ui.browseTheme', ['Browse for themes', 'Design suchen'], FileUp)] }],
      },
      {
        key: 'variants',
        words: ['Variants', 'Varianten'],
        icon: Palette,
        blocks: [
          { big: menu('', ['Variants', 'Varianten'], Palette, [looks({ model, choices: variants(model), width: 120, columns: 2 }, 'variants')]) },
          { stack: [menu('', ['Colours', 'Farben'], Palette, colours), menu('', ['Fonts', 'Schriftarten'], Type, fonts), menu('', ['Effects', 'Effekte'], Shapes, customise(designs).slice(3))] },
        ],
      },
      {
        key: 'customise',
        words: ['Customise', 'Anpassen'],
        icon: Columns2,
        blocks: [
          { big: menu('', ['Slide size', 'Foliengröße'], Columns2, [...SIZES.map(([preset, words]) => ({ id: 'design.slideSize', params: { preset, scale: 'ensureFit' }, words })), { line: true }, { id: 'ui.slideSize', words: ['Custom slide size…', 'Benutzerdefinierte Foliengröße …'] }]) },
          { big: button('ui.background', ['Format background', 'Hintergrund formatieren'], ImageIcon) },
        ],
      },
      { key: 'ideas', words: ['Ideas', 'Ideen'], icon: Lightbulb, blocks: [{ big: button('ui.ideas', ['Design ideas', 'Designideen'], Lightbulb, { on: () => model.frame.pane === 'ideas' }) }] },
    ],
  }
}
