import { List, ListItem, Section, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { when } from '../shared/format.ts'
import type { Letters as Found } from '../shared/types.ts'

const NONE: Found = { letters: [], numbers: [] }

export function Letters({ id, act }: { id: number; act: Act }) {
  const t = useT()
  const [{ letters, numbers }, setFound] = useState<Found>(NONE)
  useEffect(() => {
    void act.ask<Found>(`/c/${id}/mail`, NONE).then(setFound)
  }, [id])
  const answer = async (value: string, label: string, action: string) => {
    if (await act.run('post', action === 'add' ? '/details' : '/details/dismiss', { id, address: value, label })) setFound((found) => ({ ...found, numbers: found.numbers.filter((one) => one.value !== value) }))
  }
  return (
    <>
      {numbers.length > 0 ? (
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
      ) : null}
      {letters.length > 0 ? (
        <Section title={t('letters.recent')}>
          <List label={t('letters.recent')}>
            {letters.map((letter) => (
              <ListItem key={letter.id} title={letter.subject.slice(0, 200) || t('letters.untitled')} description={letter.preview.slice(0, 200) || undefined} meta={when(t, letter.at)} />
            ))}
          </List>
        </Section>
      ) : null}
    </>
  )
}
