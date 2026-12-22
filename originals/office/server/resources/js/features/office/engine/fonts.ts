import { getBytes } from '@/http/bytes'

const FONT_FILES = [
  'Carlito-Regular', 'Carlito-Bold', 'Carlito-Italic', 'Carlito-BoldItalic',
  'LiberationSerif-Regular', 'LiberationSerif-Bold', 'LiberationSerif-Italic', 'LiberationSerif-BoldItalic',
  'LiberationSans-Regular', 'LiberationSans-Bold', 'LiberationSans-Italic', 'LiberationSans-BoldItalic',
]

let loaded: Promise<Uint8Array[]> | null = null

export function loadFonts(): Promise<Uint8Array[]> {
  loaded ??= Promise.all(FONT_FILES.map((name) => getBytes(`/engine-fonts/${name}.ttf`).catch(() => new Uint8Array())))
  return loaded
}
