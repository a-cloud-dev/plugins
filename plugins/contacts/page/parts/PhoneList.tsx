import { List, ListItem, useT } from '@a-cloud/ui'
import { shownName } from './table.ts'
import { pageOf, short, turned } from '../shared/format.ts'
import { face, work } from '../shared/people.ts'
import type { Found } from '../shared/types.ts'

type Props = { label: string; found: Found; ids: number[]; isChoosing: boolean; writable: Set<string>; onToggle: (id: number) => void; onUnstar: (id: number) => void; onPage: (page: number) => void }

export function PhoneList({ label, found, ids, isChoosing, writable, onToggle, onUnstar, onPage }: Props) {
  const t = useT()
  return (
    <List label={label} page={pageOf(found, 100)} onPage={(way) => onPage(turned(found.page, way))}>
      {found.rows.map((row) => {
        const name = short(shownName(t, row), 200)
        const under = [row.phone, row.email, work(row)].find((one) => one !== '' && one !== name)
        const toggle = () => onToggle(row.id)
        return (
          <ListItem
            key={row.id}
            title={name}
            description={under && short(under, 200)}
            leading={[{ ...face(row.id, row.photo, name), size: 'medium' }]}
            actions={row.starred && writable.has(row.book) && !isChoosing ? [{ id: 'star', icon: 'star', label: t('unstar'), pressed: true }] : undefined}
            onAction={() => onUnstar(row.id)}
            to={isChoosing ? undefined : `/c/${row.id}`}
            checked={isChoosing ? ids.includes(row.id) : undefined}
            onCheck={isChoosing ? toggle : undefined}
            onPress={isChoosing ? toggle : undefined}
            onHold={toggle}
          />
        )
      })}
    </List>
  )
}
