const DRAWINGS: Readonly<Record<string, string>> = { document: 'docs.svg', sheet: 'sheets.svg', slides: 'slides.svg' }

export const drawingOf = (kind: string, assets: string): string => new URL(DRAWINGS[kind] ?? 'docs.svg', assets).href
