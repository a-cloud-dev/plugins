import { useState } from 'react'
import { Select } from '@/ui/kit'
import { useContactsT } from '../messages'
import { labelKey, labelText } from '../model/labels'
import { LabelDialog } from './LabelDialog'

const CUSTOM = '\u0000custom'

type Props = { label: string; value: string; presets: readonly string[]; onChange: (value: string) => void; inline?: boolean }

export function LabelSelect({ label, value, presets, onChange, inline }: Props) {
  const t = useContactsT()
  const [asking, setAsking] = useState(false)
  const known = presets.map((preset) => preset.toLowerCase())
  const current = (value.toLowerCase() === 'cell' ? 'mobile' : value).toLowerCase()
  const extra = value && !known.includes(current) && labelKey(current) === null ? [value] : []
  const options = [...presets, ...extra].map((entry) => ({ value: entry, label: labelText(entry, t) }))
  return (
    <>
      <span className={inline ? 'w-24 shrink-0' : undefined}>
        <Select
          field={!inline}
          property={inline}
          label={label}
          value={known.includes(current) ? (presets[known.indexOf(current)] ?? value) : value || 'other'}
          options={[...options, { value: CUSTOM, label: t('con.type.custom') }]}
          onChange={(next) => (next === CUSTOM ? setAsking(true) : onChange(next))}
          width={inline ? undefined : 132}
        />
      </span>
      <LabelDialog open={asking} title={t('con.type.custom')} fieldLabel={t('con.type.customName')} initial="" confirm={t('con.save')} taken={[]} onClose={() => setAsking(false)} onSubmit={(name) => { setAsking(false); onChange(name.toLowerCase()) }} />
    </>
  )
}
