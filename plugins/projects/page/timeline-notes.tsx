import { List, Row, Section, ToggleChip, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { usePlural, useText } from './model.ts'
import type { Overlap } from './roadmap-lines.ts'
import type { Bar } from './types.ts'

type NotesProps = { overlaps: Overlap[]; undated: Bar[]; onOpen: (key: string) => void }

export function TimelineNotes({ overlaps, undated, onOpen }: NotesProps) {
  const t = useText()
  const plural = usePlural()
  const [listed, setListed] = useState(false)
  return (
    <>
      {overlaps.length === 0 ? null : (
        <Section title={plural('prj.roadmap.overlaps', overlaps.length)}>
          <List label={plural('prj.roadmap.overlaps', overlaps.length)}>
            {overlaps.map(({ first, second, days }) => (
              <ListItem key={`${first.id}-${second.id}`} title={t('prj.roadmap.overlap', { second: `${second.key} ${second.summary}`.slice(0, 200), first: first.key })} meta={plural('prj.roadmap.tooEarly', days)} onPress={() => onOpen(second.key)} />
            ))}
          </List>
        </Section>
      )}
      {undated.length === 0 ? null : (
        <>
          <Row gap={2}><ToggleChip label={plural('prj.roadmap.undated', undated.length)} pressed={listed} onChange={setListed} /></Row>
          {listed ? (
            <List label={plural('prj.roadmap.undated', undated.length)}>
              {undated.map((bar) => <ListItem key={bar.id} title={bar.summary.slice(0, 500)} leading={[{ kind: 'text', text: bar.key, tone: 'muted' }]} onPress={() => onOpen(bar.key)} />)}
            </List>
          ) : null}
        </>
      )}
    </>
  )
}
