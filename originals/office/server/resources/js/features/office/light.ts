import { router } from '@inertiajs/react'
import { FileTextIcon, PresentationIcon, SheetIcon } from 'lucide-react'
import type { Translator } from '@/i18n'

export const officeTemplates = [
  { id: 'document', label: 'shell.new.document', title: 'office.untitled.docs', icon: FileTextIcon },
  { id: 'spreadsheet', label: 'shell.new.spreadsheet', title: 'office.untitled.sheets', icon: SheetIcon },
  { id: 'presentation', label: 'shell.new.presentation', title: 'office.untitled.slides', icon: PresentationIcon },
] as const

export function createOffice(template: (typeof officeTemplates)[number], t: Translator, parentId: number | null = null) {
  router.post('/office', { parentId, kind: template.id, name: t(template.title) })
}
