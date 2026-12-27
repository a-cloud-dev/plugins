import type { Engine } from '../../../../kit/shared/surface/engine.ts'

const STYLES: readonly (readonly [string, FontFaceDescriptors])[] = [
  ['Regular', {}],
  ['Bold', { weight: '700' }],
  ['Italic', { style: 'italic' }],
  ['BoldItalic', { weight: '700', style: 'italic' }],
]
const TWINS: Readonly<Record<string, string>> = {
  Carlito: 'Calibri',
  Caladea: 'Cambria',
  'Liberation Sans': 'Arial',
  'Liberation Serif': 'Times New Roman',
  'Liberation Mono': 'Courier New',
}

const fileOf = (family: string, style: string): string => `fonts/${family.replaceAll(' ', '')}-${style}.woff2`

export const offered = (families: readonly string[]): string[] =>
  [...new Set([...families.filter((name) => !(name in TWINS)), ...Object.values(TWINS)])].toSorted((one, two) => one.localeCompare(two))

export function hangFonts(assets: string): void {
  if ([...document.fonts].some(({ family }) => family in TWINS)) return
  for (const family of Object.keys(TWINS)) {
    for (const [style, face] of STYLES) document.fonts.add(new FontFace(family, `url(${new URL(fileOf(family, style), assets).href})`, face))
  }
}

export class Wardrobe {
  private tried = new Set<string>()

  constructor(private engine: Engine) {}

  async fill(): Promise<boolean> {
    const lacking = (await this.engine.call<string[]>('lacks')).filter((family) => !this.tried.has(family))
    if (lacking.length === 0) return false
    lacking.forEach((family) => this.tried.add(family))
    const sets = await Promise.all(lacking.map((family) => this.fetched(family)))
    const fonts = sets.flat()
    await Promise.all(fonts.map((font) => this.engine.call('dress', font)))
    return fonts.length > 0
  }

  private async fetched(family: string): Promise<Uint8Array[]> {
    try {
      return await Promise.all(
        STYLES.map(async ([style]) => {
          const file = fileOf(family, style)
          const answer = await fetch(new URL(file, this.engine.assets))
          if (!answer.ok) throw new Error(`${file}: ${answer.status}`)
          return new Uint8Array(await answer.arrayBuffer())
        }),
      )
    } catch {
      this.tried.delete(family)
      return []
    }
  }
}
