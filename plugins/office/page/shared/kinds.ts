export type Kind = 'document' | 'sheet' | 'slides'

const NAMES: readonly Kind[] = ['document', 'sheet', 'slides']

export const KINDS: readonly Kind[] = ['document', 'sheet']

export const FACTS = {
  document: { path: '/documents', plural: 'documents', icon: 'note', signal: 'blue' },
  sheet: { path: '/sheets', plural: 'sheets', icon: 'chart', signal: 'green' },
  slides: { path: '/slides', plural: 'presentations', icon: 'board', signal: 'orange' },
} as const

export const TEMPLATES: Record<Kind, readonly string[]> = {
  document: ['letter', 'report', 'notes', 'resume', 'proposal', 'plan', 'essay', 'newsletter', 'brochure', 'recipe'],
  sheet: ['budget', 'invoice', 'tracker', 'schedule', 'expenses', 'inventory', 'calendar', 'grades'],
  slides: ['pitch', 'project', 'review', 'training', 'lesson', 'portfolio'],
}

const EXTENSIONS: Record<Kind, readonly string[]> = {
  document: ['docx', 'docm', 'dotx', 'odt', 'rtf', 'txt', 'md'],
  sheet: ['xlsx', 'xlsm', 'ods', 'csv', 'tsv'],
  slides: ['pptx', 'pptm', 'odp'],
}

export const kindOf = (text: string | null): Kind | null => NAMES.find((kind) => kind === text) ?? null

export const extensionsOf = (kind: Kind): readonly string[] => EXTENSIONS[kind]
