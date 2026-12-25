export type Kind = 'document' | 'sheet' | 'slides'

const NAMES: readonly Kind[] = ['document', 'sheet', 'slides']

export const KINDS: readonly Kind[] = NAMES

export const FACTS = {
  document: { path: '/documents', plural: 'documents', icon: 'document' },
  sheet: { path: '/sheets', plural: 'sheets', icon: 'spreadsheet' },
  slides: { path: '/slides', plural: 'presentations', icon: 'presentation' },
} as const

export const TEMPLATES = {
  document: ['letter', 'report', 'notes', 'resume', 'proposal', 'plan', 'essay', 'newsletter', 'brochure', 'recipe'],
  sheet: ['budget', 'invoice', 'tracker', 'schedule', 'expenses', 'inventory', 'calendar', 'grades'],
  slides: ['pitch', 'project', 'review', 'training', 'lesson', 'portfolio'],
} as const satisfies Record<Kind, readonly string[]>

export const kindOf = (text: string | null): Kind | null => NAMES.find((kind) => kind === text) ?? null
