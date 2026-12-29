import { MultiSelectField, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk } from './act.ts'

const cleaned = (typed: string): string => typed.trim().replace(/^#+/, '').toLowerCase().split(/\s+/).join('-').replaceAll(',', '')

export function LabelField({ space, values, onChange }: { space: string; values: string[]; onChange: (labels: string[]) => void }) {
  const t = useT()
  const { ask } = useAsk()
  const [known, setKnown] = useState<string[]>([])
  useEffect(() => void ask<string[]>(`/spaces/${space}/labels`, []).then(setKnown), [space])
  const options = [...new Set([...known, ...values])].map((value) => ({ value, label: value }))
  return <MultiSelectField label={t('labels')} values={values} options={options} onChange={(labels) => onChange([...labels])} onCreate={(name) => onChange([...new Set([...values, cleaned(name)])])} />
}
