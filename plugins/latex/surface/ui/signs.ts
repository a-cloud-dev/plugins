import type { IconName } from '@a-cloud/ui/surface-react'

export type Sign = { icon: IconName | 'tex' | 'code'; tone: 'gray' | 'amber' | 'green' | 'blue' | 'red' | 'violet' | 'orange' | 'teal' | 'pink' }

const SIGNS: [string, Sign][] = [
  ['tex ltx dtx ins', { icon: 'tex', tone: 'green' }],
  ['bib', { icon: 'citation', tone: 'orange' }],
  ['bst bbx cbx bbl', { icon: 'citation', tone: 'gray' }],
  ['sty cls def cfg fd clo ldf', { icon: 'package', tone: 'violet' }],
  ['png jpg jpeg webp gif', { icon: 'picture', tone: 'blue' }],
  ['svg eps ps tikz pgf asy', { icon: 'shapes', tone: 'pink' }],
  ['pdf', { icon: 'pdf', tone: 'red' }],
  ['csv tsv dat', { icon: 'table', tone: 'teal' }],
  ['xls xlsx ods', { icon: 'spreadsheet', tone: 'green' }],
  ['doc docx odt', { icon: 'document', tone: 'blue' }],
  ['ppt pptx odp', { icon: 'presentation', tone: 'orange' }],
  ['py r m jl js ts c h cpp hpp java rs go sh lua json xml html css yml yaml toml sql hs f90 ipynb', { icon: 'code', tone: 'amber' }],
  ['md txt', { icon: 'align-left', tone: 'gray' }],
  ['ttf otf pfb woff woff2', { icon: 'styles', tone: 'gray' }],
  ['zip gz tar', { icon: 'archive', tone: 'gray' }],
]

const KNOWN = new Map(SIGNS.flatMap(([endings, sign]) => endings.split(' ').map((ending) => [ending, sign] as const)))
const NAMED = new Map<string, Sign>([['makefile', { icon: 'code', tone: 'amber' }], ['latexmkrc', { icon: 'code', tone: 'amber' }], ['.latexmkrc', { icon: 'code', tone: 'amber' }]])
const OTHER: Sign = { icon: 'file', tone: 'gray' }

export function signOf(path: string): Sign {
  const name = path.slice(path.lastIndexOf('/') + 1).toLowerCase()
  const ending = name.includes('.') ? name.slice(name.lastIndexOf('.') + 1) : ''
  return NAMED.get(name) ?? KNOWN.get(ending) ?? OTHER
}
