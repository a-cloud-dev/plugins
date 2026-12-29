import { List, ListItem, Section, useState, useT } from '@a-cloud/ui'
import { remove, type InheritedRow } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { addressTitle, fill } from '../shared/format.ts'
import { useGoing } from '../shared/visit.ts'
import { boxPath, ownSetupPath, shownBox } from '../shared/paths.ts'
import type { TabProps } from './tab.ts'

export function InheritedTab({ view: { inherited }, teller, here }: TabProps) {
  const t = useT()
  const visit = useGoing()
  const [asked, setAsked] = useState<InheritedRow | null>(null)
  if (inherited.length === 0) return null
  const drop = ({ id, key }: InheritedRow) => void teller.run('delete', remove(`/inherited/${id}`), {}, key === shownBox() ? ownSetupPath('accounts') : here)
  const actions = [
    { id: 'open', icon: 'inbox' as const, label: t('box.open') },
    { id: 'remove', icon: 'trash' as const, label: t('remove') },
  ]
  return (
    <Section title={t('left.title')} hint={t('left.why')}>
      <List>
        {inherited.map((row) => (
          <ListItem key={row.id} title={addressTitle(row.address)} leading={[{ kind: 'icon', icon: 'inbox', label: t('nav.mailboxes') }]} actions={actions} onAction={(id) => (id === 'open' ? void visit('get', boxPath(row.key)) : setAsked(row))} />
        ))}
      </List>
      {asked ? <Confirm title={fill(t('left.remove'), { address: addressTitle(asked.address) })} why={t('left.remove.why')} onClose={() => setAsked(null)} onYes={() => drop(asked)} /> : null}
    </Section>
  )
}
