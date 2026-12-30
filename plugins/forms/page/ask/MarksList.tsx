import { List, ListItem, Stack, Text, useFormat, useT } from '@a-cloud/ui'

export type Mark = { item: string; title: string; said: string; points: number | null; of: number; rights: string[]; words: string }
export type Marks = { got: number; of: number; waiting: number; marks: Mark[] }

export function MarksList({ marks }: { marks: Marks }) {
  const t = useT()
  const { fill, many } = useFormat()
  const about = ({ said, rights, words }: Mark) => [said || '—', rights.length === 0 ? '' : fill('marks.right', { words: rights.join(', ') }), words].filter((part) => part !== '').join(' · ')
  return (
    <Stack gap={3}>
      <Text size="large">{fill('marks.sum', { got: marks.got, of: marks.of })}</Text>
      {marks.waiting > 0 ? <Text tone="muted">{many('marks.waiting', marks.waiting)}</Text> : null}
      <List label={t('marks')}>
        {marks.marks.map((mark) => (
          <ListItem key={mark.item} title={mark.title || t('ask.untitled')} description={about(mark).slice(0, 1500)} wrap trailing={[{ kind: 'chip', label: mark.points === null ? t('marks.open') : fill('marks.of', { got: mark.points, of: mark.of }), signal: mark.points === null ? 'gray' : mark.points === mark.of ? 'green' : 'amber' }]} />
        ))}
      </List>
    </Stack>
  )
}
