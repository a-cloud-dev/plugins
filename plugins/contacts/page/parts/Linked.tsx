import { Property, Text } from '@a-cloud/ui'

type Props = { label: string; value: string; href: string | null }

export function Linked({ label, value, href }: Props) {
  return (
    <Property label={label.slice(0, 200)} to={href ?? undefined} copy={value.startsWith('/') ? undefined : value.slice(0, 1000)}>
      <Text>{value}</Text>
    </Property>
  )
}
