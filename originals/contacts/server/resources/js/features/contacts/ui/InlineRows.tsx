import type { Address, ContactFields, LabeledValue } from '@/types/api'
import { CommitInput } from '@/ui/CommitInput'
import { IconButton, IconLink } from '@/ui/Button'
import { Property } from '@/ui/kit'
import { useContactsT, type ContactsKey } from '../messages'
import { PHONE_LABELS, PRESET_LABELS, mapsHref, addressLines, telHref, websiteHref } from '../model/display'
import { labelText } from '../model/labels'
import type { Save } from '../state/inline'
import { LabelSelect } from './LabelSelect'
import { ExternalLinkIcon, XIcon } from 'lucide-react'

export type Kind = 'emails' | 'phones' | 'urls' | 'addresses'

const TITLE: Record<Kind, ContactsKey> = { emails: 'con.field.email', phones: 'con.field.phone', urls: 'con.field.website', addresses: 'con.field.address' }
const INPUT = { emails: 'email', phones: 'tel', urls: 'url' } as const
const OPEN = { emails: (value: string) => `mailto:${value}`, phones: telHref, urls: (value: string) => websiteHref(value) }

type Props = { kind: Exclude<Kind, 'addresses'>; fields: ContactFields; save: Save; writable: boolean; adding: boolean; onAdded: () => void }

const reveal = 'md:opacity-0 md:group-focus-within/value:opacity-100 md:group-hover/value:opacity-100'

export function ValueRows({ kind, fields, save, writable, adding, onAdded }: Props) {
  const t = useContactsT()
  const rows = fields[kind]
  const presets = kind === 'phones' ? PHONE_LABELS : PRESET_LABELS
  const replace = (index: number, change: Partial<LabeledValue>) => save({ [kind]: rows.map((row, at) => (at === index ? { ...row, ...change } : row)) })
  const title = t(TITLE[kind])
  const row = (entry: LabeledValue | null, index: number) => {
    const first = index === 0
    const open = entry ? OPEN[kind](entry.value) : undefined
    return (
      <Property key={entry ? index : 'new'} label={first ? title : ''}>
        <div className="group/value flex w-full min-w-0 items-center gap-x-1 max-sm:flex-wrap">
          <div className="min-w-0 flex-1 max-sm:basis-full">
            <CommitInput
              label={title}
              type={INPUT[kind]}
              wrap
              autoFocus={entry === null}
              readOnly={!writable}
              value={entry?.value ?? ''}
              onCommit={(text) => {
                if (entry) void replace(index, { value: text })
                else {
                  onAdded()
                  if (text.trim()) void save({ [kind]: [...rows, { label: kind === 'phones' ? 'mobile' : 'home', value: text }] })
                }
              }}
            />
          </div>
          {entry && writable ? (
            <LabelSelect inline label={t('con.type.label')} value={entry.label} presets={presets} onChange={(label) => void replace(index, { label })} />
          ) : entry ? (
            <span className="px-2 text-xs text-subtle">{labelText(entry.label, t)}</span>
          ) : null}
          {entry && open ? (
            <span className={reveal}>
              <IconLink href={open} icon={ExternalLinkIcon} label={t('con.open', { name: entry.value })} target={kind === 'urls' ? '_blank' : undefined} />
            </span>
          ) : null}
          {entry && writable ? (
            <span className={reveal}>
              <IconButton small icon={XIcon} label={t('con.row.remove')} onClick={() => void save({ [kind]: rows.filter((_, at) => at !== index) })} />
            </span>
          ) : null}
        </div>
      </Property>
    )
  }
  return (
    <>
      {rows.map((entry, index) => row(entry, index))}
      {adding ? row(null, rows.length) : null}
    </>
  )
}

type Part = 'street' | 'postalCode' | 'locality' | 'region' | 'country'

type AddressProps = { fields: ContactFields; save: Save; writable: boolean; adding: boolean; onAdded: () => void }

export function AddressRows({ fields, save, writable, adding, onAdded }: AddressProps) {
  const t = useContactsT()
  const rows = fields.addresses
  const replace = (index: number, change: Partial<Address>) => save({ addresses: rows.map((row, at) => (at === index ? { ...row, ...change } : row)) })
  const blank: Address = { label: 'home', street: '', postalCode: '', locality: '', region: '', country: '' }
  const label: Record<Part, ContactsKey> = { street: 'con.field.street', postalCode: 'con.field.postalCode', locality: 'con.field.city', region: 'con.field.region', country: 'con.field.country' }
  const row = (entry: Address | null, index: number) => {
    const current = entry ?? blank
    const field = (part: Part, autoFocus = false) => (
      <CommitInput
        label={t(label[part])}
        placeholder={t(label[part])}
        autoFocus={autoFocus}
        readOnly={!writable}
        value={current[part]}
        onCommit={(text) => {
          if (entry) void replace(index, { [part]: text })
          else {
            onAdded()
            if (text.trim()) void save({ addresses: [...rows, { ...blank, [part]: text }] })
          }
        }}
      />
    )
    return (
      <Property key={entry ? index : 'new'} label={index === 0 ? t('con.field.address') : ''}>
        <div className="group/value flex w-full min-w-0 items-start gap-1 max-sm:flex-wrap">
          <div className="flex min-w-0 flex-1 flex-col max-sm:basis-full">
            {field('street', entry === null)}
            <div className="grid sm:grid-cols-2">
              {field('postalCode')}
              {field('locality')}
            </div>
            <div className="grid sm:grid-cols-2">
              {field('region')}
              {field('country')}
            </div>
          </div>
          {entry && writable ? (
            <div className="flex flex-row items-center">
              <LabelSelect inline label={t('con.type.label')} value={entry.label} presets={PRESET_LABELS} onChange={(next) => void replace(index, { label: next })} />
              <span className={reveal}>
                <IconLink href={mapsHref(addressLines(entry))} icon={ExternalLinkIcon} label={t('con.open', { name: addressLines(entry).join(', ') })} target="_blank" />
                <IconButton small icon={XIcon} label={t('con.row.remove')} onClick={() => void save({ addresses: rows.filter((_, at) => at !== index) })} />
              </span>
            </div>
          ) : null}
        </div>
      </Property>
    )
  }
  return (
    <>
      {rows.map((entry, index) => row(entry, index))}
      {adding ? row(null, rows.length) : null}
    </>
  )
}
