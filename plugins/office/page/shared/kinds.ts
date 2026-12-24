export type Kind = 'document' | 'sheet' | 'slides'

const NAMES: readonly Kind[] = ['document', 'sheet', 'slides']

export const KINDS: readonly Kind[] = NAMES

export const FACTS = {
  document: { path: '/documents', plural: 'documents', icon: 'note', file: { asset: 'docs.svg' }, colour: '#2b63c9' },
  sheet: { path: '/sheets', plural: 'sheets', icon: 'chart', file: { asset: 'sheets.svg' }, colour: '#1a7a45' },
  slides: { path: '/slides', plural: 'presentations', icon: 'board', file: { asset: 'slides.svg' }, colour: '#c2541b' },
} as const

export const TEMPLATES = {
  document: ['letter', 'report', 'notes', 'resume', 'proposal', 'plan', 'essay', 'newsletter', 'brochure', 'recipe'],
  sheet: ['budget', 'invoice', 'tracker', 'schedule', 'expenses', 'inventory', 'calendar', 'grades'],
  slides: ['pitch', 'project', 'review', 'training', 'lesson', 'portfolio'],
} as const satisfies Record<Kind, readonly string[]>

const EXTENSIONS: Record<Kind, readonly string[]> = {
  document: ['docx', 'docm', 'dotx', 'odt', 'rtf', 'txt', 'md'],
  sheet: ['xlsx', 'xlsm', 'ods', 'csv', 'tsv'],
  slides: ['pptx', 'pptm'],
}

export const kindOf = (text: string | null): Kind | null => NAMES.find((kind) => kind === text) ?? null

export const extensionsOf = (kind: Kind): readonly string[] => EXTENSIONS[kind]
