import { useState } from 'react'
import type { ContactFields } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { CommitInput } from '@/ui/CommitInput'
import { Icon } from '@/ui/Icon'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { DateField, Property, TagChip } from '@/ui/kit'
import { notifyError } from '@/ui/hooks/snackbar'
import { isYearless, parseBirthday, yearlessInput } from '../model/birthday'
import { STARRED } from '../model/display'
import { birthdayText, labelText } from '../model/labels'
import { addPendingLabel, mergeLabels, usePendingLabels } from '../model/pendingLabels'
import type { Save } from '../state/inline'
import { useContacts } from '../state/context'
import { LabelDialog } from './LabelDialog'
import { PlusIcon, XIcon } from 'lucide-react'

type Props = { fields: ContactFields; save: Save; writable: boolean }

const hide = 'md:opacity-0 md:group-focus-within/value:opacity-100 md:group-hover/value:opacity-100'

export function SimpleRows({ fields, save, writable }: Props) {
  const { t } = useContacts()
  const text = (key: 'organization' | 'jobTitle' | 'nickname', label: string) =>
    writable || fields[key] ? (
      <Property label={label}>
        <CommitInput label={label} readOnly={!writable} value={fields[key]} onCommit={(value) => void save({ [key]: value })} />
      </Property>
    ) : null
  const birthday = fields.birthday
  return (
    <>
      {text('organization', t('con.field.company'))}
      {text('jobTitle', t('con.field.jobTitle'))}
      {text('nickname', t('con.field.nickname'))}
      {writable || birthday ? (
        <Property label={t('con.birthday')}>
          {birthday && isYearless(birthday) ? (
            <CommitInput
              label={t('con.birthday')}
              placeholder={t('con.birthday.yearless')}
              readOnly={!writable}
              value={yearlessInput(birthday, t.locale)}
              onCommit={(text) => {
                const parsed = parseBirthday(text)
                if (parsed === undefined) notifyError(t('con.birthday.invalid'))
                else void save({ birthday: parsed })
              }}
            />
          ) : writable ? (
            <DateField plain placeholder={'\u2014'} locale={t.locale} label={t('con.birthday')} value={birthday} onChange={(iso) => void save({ birthday: iso })} openLabel={t('con.birthday.open')} />
          ) : (
            <span className="px-2">{birthdayText(birthday ?? '', t.locale)}</span>
          )}
        </Property>
      ) : null}
      {fields.dates.map((entry, index) => (
        <Property key={`d${index}`} label={labelText(entry.label, t)}>
          <div className="group/value flex w-full items-center">
            {writable ? (
              <DateField plain locale={t.locale} label={labelText(entry.label, t)} value={entry.value} onChange={(iso) => void save({ dates: iso ? fields.dates.map((row, at) => (at === index ? { ...row, value: iso } : row)) : fields.dates.filter((_, at) => at !== index) })} openLabel={t('con.birthday.open')} />
            ) : (
              <span className="px-2">{birthdayText(entry.value, t.locale)}</span>
            )}
          </div>
        </Property>
      ))}
      {fields.custom.map((entry, index) => (
        <Property key={`c${index}`} label={entry.label}>
          <div className="group/value flex w-full items-center">
            <CommitInput label={entry.label} readOnly={!writable} value={entry.value} onCommit={(value) => void save({ custom: fields.custom.map((row, at) => (at === index ? { ...row, value } : row)) })} />
            {writable ? (
              <span className={hide}>
                <IconButton small icon={XIcon} label={t('con.row.remove')} onClick={() => void save({ custom: fields.custom.filter((_, at) => at !== index) })} />
              </span>
            ) : null}
          </div>
        </Property>
      ))}
      {writable || fields.notes ? (
        <Property label={t('con.notes')}>
          <CommitInput multiline label={t('con.notes')} readOnly={!writable} value={fields.notes} onCommit={(value) => void save({ notes: value })} />
        </Property>
      ) : null}
    </>
  )
}

export function LabelsRow({ fields, save, writable }: Props) {
  const { t, counts } = useContacts()
  const pending = usePendingLabels()
  const [asking, setAsking] = useState(false)
  const known = mergeLabels(counts.labels.map((entry) => entry.name).filter((name) => name !== STARRED), pending)
  const value = fields.labels
  if (!writable && value.length === 0) return null
  const entries: MenuEntry[] = [
    ...known.map((name): MenuEntry => ({ id: `label:${name}`, label: name, checked: value.includes(name), onSelect: () => void save({ labels: value.includes(name) ? value.filter((entry) => entry !== name) : [...value, name] }) })),
    ...(known.length > 0 ? [{ kind: 'separator', id: 'sep' } satisfies MenuEntry] : []),
    { id: 'new', label: t('con.label.new'), icon: <Icon icon={PlusIcon} size={16} />, onSelect: () => setAsking(true) },
  ]
  return (
    <Property label={t('con.col.labels')}>
      <div className="flex flex-wrap items-center gap-1 py-1">
        {value.map((name) => (
          <TagChip key={name} label={name} onDelete={writable ? () => void save({ labels: value.filter((entry) => entry !== name) }) : undefined} deleteLabel={t('con.label.removeFrom', { name })} />
        ))}
        {writable ? <Menu trigger={<Button variant="quiet" compact icon={PlusIcon}>{t('con.label.add')}</Button>} entries={entries} /> : null}
      </div>
      <LabelDialog
        open={asking}
        title={t('con.label.new')}
        initial=""
        confirm={t('con.label.apply')}
        taken={known}
        onClose={() => setAsking(false)}
        onSubmit={(name) => {
          setAsking(false)
          addPendingLabel(pending, name)
          void save({ labels: [...value, name] })
        }}
      />
    </Property>
  )
}
