import { Button } from '@/ui/Button'
import { Icon } from '@/ui/Icon'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { TagChip } from '@/ui/kit'
import { useContactsT } from '../messages'
import { FormField } from './FormRows'
import { PlusIcon } from 'lucide-react'

type Props = { value: readonly string[]; known: readonly string[]; onChange: (labels: string[]) => void; onNew: () => void }

export function ContactLabelsField({ value, known, onChange, onNew }: Props) {
  const t = useContactsT()
  const entries: MenuEntry[] = [
    ...known.map((name): MenuEntry => ({ id: `label:${name}`, label: name, checked: value.includes(name), onSelect: () => onChange(value.includes(name) ? value.filter((entry) => entry !== name) : [...value, name]) })),
    ...(known.length > 0 ? [{ kind: 'separator', id: 'sep' } satisfies MenuEntry] : []),
    { id: 'new', label: t('con.label.new'), icon: <Icon icon={PlusIcon} size={16} />, onSelect: onNew },
  ]
  return (
    <FormField label={t('con.col.labels')}>
      <div className="flex flex-wrap items-center gap-1">
        {value.map((name) => (
          <TagChip key={name} label={name} onDelete={() => onChange(value.filter((entry) => entry !== name))} deleteLabel={t('con.label.removeFrom', { name })} />
        ))}
        <Menu trigger={<Button variant="quiet" compact icon={PlusIcon}>{t('con.label.add')}</Button>} entries={entries} />
      </div>
    </FormField>
  )
}
