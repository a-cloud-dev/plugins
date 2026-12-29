import { MultiSelectField, Property } from '@a-cloud/ui'
import { useLatest } from './latest.ts'
import { useText } from './model.ts'

type LabelsProps = { value: string[]; known: string[]; title?: string; disabled?: boolean; plain?: boolean; onChange: (labels: string[]) => unknown }

export function Labels({ value: kept, known, title, disabled = false, plain = false, onChange }: LabelsProps) {
  const t = useText()
  const label = title ?? t('prj.field.labels')
  const [value, set] = useLatest(kept, onChange)
  const add = (text: string) => void set([...new Set([...value, ...text.split(/\s+/).filter(Boolean)])])
  const options = [...new Set([...value, ...known])].map((name) => ({ value: name, label: name }))
  const field = <MultiSelectField label={label} disabled={disabled} values={value} options={options} onChange={(next) => void set(next)} onCreate={add} />
  return plain ? field : <Property label={label}>{field}</Property>
}
