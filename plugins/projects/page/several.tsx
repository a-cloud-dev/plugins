import { MultiSelectField } from '@a-cloud/ui'
import { useLatest } from './latest.ts'

type Choice = Parameters<typeof MultiSelectField>[0]['options'][number]
type SeveralProps = { label: string; disabled?: boolean; values: string[]; options: Choice[]; onChange: (next: string[], before: string[]) => unknown }

export function Several({ label, disabled = false, values, options, onChange }: SeveralProps) {
  const [shown, set] = useLatest(values, onChange)
  return <MultiSelectField label={label} disabled={disabled} values={shown} options={options} onChange={(next) => void set(next)} />
}
