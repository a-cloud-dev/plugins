import { List, ListItem, Section, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { when } from '../shared/format.ts'
import type { Letter } from '../shared/types.ts'

export function Letters({ id, act }: { id: number; act: Act }) {
  const t = useT()
  const [letters, setLetters] = useState<Letter[]>([])
  useEffect(() => {
    void act.ask<Letter[]>(`/c/${id}/mail`, []).then(setLetters)
  }, [id])
  if (letters.length === 0) return null
  return (
    <Section title={t('letters.recent')}>
      <List label={t('letters.recent')}>
        {letters.map((letter) => (
          <ListItem key={letter.id} title={letter.subject.slice(0, 200) || t('letters.untitled')} description={letter.preview.slice(0, 200) || undefined} meta={when(t, letter.at)} />
        ))}
      </List>
    </Section>
  )
}
