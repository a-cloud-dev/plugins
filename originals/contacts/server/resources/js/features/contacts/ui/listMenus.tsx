import type { ContactSummary } from '@/types/api'
import type { MenuEntry } from '@/ui/Menu'
import type { ContactsTranslator } from '../messages'
import { labelState, type Selection } from '../model/selection'
import { Icon, type LucideIcon } from '@/ui/Icon'
import { DownloadIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react'

export function rowMenu(args: { t: ContactsTranslator; entry: ContactSummary; name: string; canWrite: boolean; onEdit: (entry: ContactSummary) => void; onExport: (entry: ContactSummary) => void; onDelete: (entry: ContactSummary) => void }): MenuEntry[] {
  const { t, entry, canWrite, onEdit, onExport, onDelete } = args
  const icon = (name: LucideIcon) => <Icon icon={name} size={16} />
  const exportEntry: MenuEntry = { id: 'export', label: t('con.export.one'), icon: icon(DownloadIcon), onSelect: () => onExport(entry) }
  if (!canWrite) return [exportEntry]
  return [
    { id: 'edit', label: t('con.edit'), icon: icon(PencilIcon), onSelect: () => onEdit(entry) },
    exportEntry,
    { kind: 'separator', id: 'sep' },
    { id: 'delete', label: t('con.delete'), icon: icon(Trash2Icon), danger: true, onSelect: () => onDelete(entry) },
  ]
}

type LabelArgs = { t: ContactsTranslator; selection: Selection; known: readonly string[]; onToggle: (name: string, on: boolean) => void; onNew: () => void }

export function selectionLabelEntries({ t, selection, known, onToggle, onNew }: LabelArgs): MenuEntry[] {
  return [
    { kind: 'heading', id: 'heading', label: t('con.label.applyTo') },
    ...known.map((name): MenuEntry => ({ id: `label:${name}`, label: name, checked: labelState(selection, name) === true, onSelect: () => onToggle(name, labelState(selection, name) !== true) })),
    { kind: 'separator', id: 'sep' },
    { id: 'new', label: t('con.label.new'), icon: <Icon icon={PlusIcon} size={16} />, onSelect: onNew },
  ]
}
