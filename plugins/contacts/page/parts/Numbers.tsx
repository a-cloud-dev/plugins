import { List, ListItem, Section, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { Labeled } from '../shared/types.ts'

const NONE: Labeled[] = []

export function Numbers({ id, act }: { id: number; act: Act }) {
  const t = useT()
  const [numbers, setNumbers] = useState(NONE)
  useEffect(() => {
    void act.ask<Labeled[]>(`/c/${id}/numbers`, NONE).then(setNumbers)
  }, [id])
  const answer = async (value: string, label: string, action: string) => {
    if (await act.run('post', action === 'add' ? '/details' : '/details/dismiss', { id, address: value, label })) setNumbers((found) => found.filter((one) => one.value !== value))
  }
  if (numbers.length === 0) return null
  return (
    <Section title={t('numbers')} hint={t('numbers.hint')}>
      <List label={t('numbers')}>
        {numbers.map(({ label, value }) => (
          <ListItem
            key={value}
            title={value}
            description={t(`kind.${label}`)}
            actions={[
              { id: 'add', icon: 'plus', label: t('details.add') },
              { id: 'not', icon: 'close', label: t('numbers.not') },
            ]}
            onAction={(action) => void answer(value, label, action)}
          />
        ))}
      </List>
    </Section>
  )
}
