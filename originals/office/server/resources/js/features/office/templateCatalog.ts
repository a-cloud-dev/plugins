import type { Locale } from '@/i18n/locale'
import type { MessageKey } from '@/i18n'

export const templateGroups = {
  document: ['resume', 'letter', 'proposal', 'report', 'notes', 'brochure', 'newsletter', 'recipe', 'essay', 'plan'],
  spreadsheet: ['budget', 'invoice', 'tracker', 'schedule', 'expenses', 'inventory', 'calendar', 'grades'],
  presentation: ['pitch', 'lesson', 'portfolio', 'project', 'training', 'review'],
} as const

export type TemplateKind = keyof typeof templateGroups
export type TemplateId = (typeof templateGroups)[TemplateKind][number]

export function templateLabel(id: TemplateId): MessageKey {
  return `shell.template.${id}`
}

export function templateImage(id: TemplateId, locale: Locale): string {
  return `/templates/${id}-${locale}.png`
}
