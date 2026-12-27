import { ListItem } from '@a-cloud/ui'
import { link, short } from '../shared/format.ts'

const LONGEST_ROW_LINK = 500

type Props = { label: string; kind: string; value: string; href: string | null }

export function Linked({ label, kind, value, href }: Props) {
  return <ListItem title={short(value)} description={short(kind === '' ? label : `${label} · ${kind}`, 200)} to={link(href, LONGEST_ROW_LINK)} copy={value.startsWith('/') ? undefined : link(value)} />
}
