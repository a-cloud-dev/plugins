import { LOADABLE_FAMILIES, type FontGroup } from './families'

const requested = new Map<string, Promise<unknown>>()

export function ensureFamily(name: string): Promise<unknown> | null {
  const family = LOADABLE_FAMILIES.find((candidate) => candidate.name.toLowerCase() === name.trim().toLowerCase())
  if (!family) return null
  const known = requested.get(family.name)
  if (known) return known
  const started = family.load().catch(() => {
    requested.delete(family.name)
  })
  requested.set(family.name, started)
  return started
}

export function ensureAll(): void {
  for (const family of LOADABLE_FAMILIES) ensureFamily(family.name)
}

export type FontEntry = { name: string; group: FontGroup | 'standard' }

export const STANDARD_FONTS: readonly string[] = ['Arial', 'Calibri', 'Cambria', 'Courier New', 'Georgia', 'Times New Roman', 'Verdana']

export function fontCatalogue(): FontEntry[] {
  return [...STANDARD_FONTS.map((name): FontEntry => ({ name, group: 'standard' })), ...LOADABLE_FAMILIES.map((family): FontEntry => ({ name: family.name, group: family.group }))]
}
