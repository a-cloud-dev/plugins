import { Property, RichText, Text } from '@a-cloud/ui'

type Props = { label: string; value: string; href: string | null }

const linked = (text: string, href: string) => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text, marks: [{ type: 'link', attrs: { href } }] }] }] })

export function Linked({ label, value, href }: Props) {
  return <Property label={label}>{href === null ? <Text>{value}</Text> : <RichText readOnly label={label} value={linked(value, href)} />}</Property>
}
