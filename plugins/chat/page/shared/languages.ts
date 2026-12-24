export type Family = 'curly' | 'hash' | 'sql' | 'markup'

const NAMED: Record<Family, string> = {
  curly: 'c cpp cs csharp css dart go java javascript js json jsx kotlin php rust rs scss swift ts tsx typescript',
  hash: 'bash dockerfile perl py python r rb ruby sh shell toml yaml yml',
  sql: 'sql',
  markup: 'html svg xml',
}

const KNOWN = new Map(Object.entries(NAMED).flatMap(([family, names]) => names.split(' ').map((name) => [name, family as Family] as const)))

const GUESSED: [Family, RegExp][] = [
  ['markup', /^\s*<[a-z!?][^>]*>/i],
  ['sql', /^\s*(select\s[\s\S]*\sfrom|insert\s+into|update\s+\S+\s+set|delete\s+from|create\s+table|alter\s+table)\s/i],
  ['hash', /^#!\/|^\s*(def \w+\(.*\).*:|class \w+.*:|from \S+ import .+|import \w+)\s*$|^(\$ |sudo |apt |git |npm |docker |cd |echo )/m],
  ['curly', /\b(const|let|var)\s+(mut\s+)?\w+[^=\n]*=|=>|\b(fn|func|function)\s+\w+\s*\(|\b(public|private|static)\s+\w+|#include\s*<|^\s*[{[]\s*("|\{|$)|[\w.#-]+\s*\{[^}]*:[^}]*;/m],
]

export type Listing = { language: string; family: Family | null; code: string }

export function listingOf(text: string): Listing {
  const [, first = '', rest = ''] = /^([A-Za-z]{1,12})[ \t]*\n([\s\S]+)$/.exec(text) ?? []
  const family = KNOWN.get(first.toLowerCase())
  if (family !== undefined) return { language: first, family, code: rest }
  return { language: '', family: GUESSED.find(([, sign]) => sign.test(text))?.[0] ?? null, code: text }
}
