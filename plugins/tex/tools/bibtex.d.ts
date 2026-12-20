export type BibEntry = {
  type: string
  key: string
  fields: Record<string, string>
}

export function parseBibEntries(text: string): BibEntry[]
export function buildBibliography(auxText: string | undefined, sources: [string, string][]): string | null
