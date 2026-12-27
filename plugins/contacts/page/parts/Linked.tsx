import { ListItem } from '@a-cloud/ui'
import { link, short } from '../shared/format.ts'

type Props = { label: string; kind: string; value: string; href: string | null }

export function Linked({ label, kind, value, href }: Props) {
  return <ListItem title={short(value)} description={short(kind === '' ? label : `${label} · ${kind}`, 200)} to={link(href)} copy={value.startsWith('/') ? undefined : link(value)} />
}
