import { Property, Text } from '@a-cloud/ui'
import { link, short } from '../shared/format.ts'

type Props = { label: string; value: string; href: string | null }

export function Linked({ label, value, href }: Props) {
  return (
    <Property label={short(label, 200)} to={link(href)} copy={value.startsWith('/') ? undefined : link(value)}>
      <Text>{short(value, 20_000)}</Text>
    </Property>
  )
}
