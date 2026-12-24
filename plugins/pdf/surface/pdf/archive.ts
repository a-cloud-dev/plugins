import type { Words } from '../core/words.ts'

export type Hindrance = { clause: string; page: number | null; name: string | null }

const REASONS: Record<string, Words> = {
  '6.2.11.4': ['A font is missing in the file', 'Eine Schrift fehlt in der Datei'],
  '6.2.4.3': ['Colours for printing (CMYK) without a colour profile', 'Druckfarben (CMYK) ohne Farbprofil'],
  '6.2.4.4': ['A spot colour is not described clearly', 'Eine Sonderfarbe ist nicht eindeutig beschrieben'],
  '6.2.10': ['Transparent parts without a colour profile', 'Durchsichtige Stellen ohne Farbprofil'],
  '6.3.1': ['Sound, film or 3D is not allowed', 'Ton, Film oder 3D ist nicht erlaubt'],
  '6.3.3': ['A comment or field has no fixed look', 'Ein Kommentar oder Feld hat kein festes Aussehen'],
  '6.8': ['Attached files. Remove them first', 'Angehängte Dateien. Entferne sie vorher'],
}

const PREFIX = 'archive: '

export function hindrancesOf(cause: unknown): Hindrance[] | null {
  const text = cause instanceof Error ? cause.message : String(cause)
  if (!text.startsWith(PREFIX)) return null
  try {
    const held: unknown = JSON.parse(text.slice(PREFIX.length))
    return Array.isArray(held) ? (held as Hindrance[]) : null
  } catch {
    return null
  }
}

export function reasonsOf(all: readonly Hindrance[]): { words: Words; names: string[] }[] {
  const found = new Map<string, { words: Words; names: string[] }>()
  for (const { clause, name } of all) {
    const known = REASONS[clause]
    const key = known ? clause : 'other'
    const held = found.get(key) ?? { words: known ?? (['Something in the file does not follow the standard', 'Etwas in der Datei folgt nicht der Norm'] as const), names: [] }
    const told = known ? (clause === '6.2.11.4' ? name : null) : `ISO 19005-2, ${clause}`
    if (told && !held.names.includes(told)) held.names.push(told)
    found.set(key, held)
  }
  return [...found.values()]
}
