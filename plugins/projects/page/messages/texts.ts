export type Texts = Record<string, Record<string, readonly [string, string]>>

export function flat(texts: Texts, language: 0 | 1): Record<string, string> {
  const named = Object.entries(texts).flatMap(([area, entries]) => Object.entries(entries).map(([name, pair]) => [name === '' ? `prj.${area}` : `prj.${area}.${name}`, pair[language]]))
  return Object.fromEntries(named)
}
