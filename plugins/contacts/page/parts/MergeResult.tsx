import { Text, useFormat } from '@a-cloud/ui'
import { short } from '../shared/format.ts'
import { lines, role } from '../shared/people.ts'
import type { Fields } from '../shared/types.ts'

export function MergeResult({ fields }: { fields: Fields }) {
  const { fill } = useFormat()
  const parts = [fields.name, role(fields), ...fields.emails.map((one) => one.value), ...fields.phones.map((one) => one.value), ...fields.addresses.map(lines)].filter((part) => part !== '')
  return <Text tone="muted">{fill('merge.result', { result: short(parts.join(' · '), 1000) })}</Text>
}
