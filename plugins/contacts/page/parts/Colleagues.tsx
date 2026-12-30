import { List, ListItem, Section, useT } from '@a-cloud/ui'
import { short } from '../shared/format.ts'
import type { Colleague } from '../shared/types.ts'

type Props = { people: Colleague[] }

export function Colleagues({ people }: Props) {
  const t = useT()
  return (
    <List label={t('nav.directory')}>
      {people.map(({ id, name, account }) => (
        <ListItem key={id} title={short(name, 200)} description={short(account, 200)} leading={[{ kind: 'avatar', name: short(name, 100) || '?' }]} to={`/directory/${encodeURIComponent(id)}`} />
      ))}
    </List>
  )
}

export function FromDirectory({ people }: Props) {
  const t = useT()
  if (people.length === 0) return null
  return (
    <Section title={t('nav.directory')}>
      <Colleagues people={people} />
    </Section>
  )
}
