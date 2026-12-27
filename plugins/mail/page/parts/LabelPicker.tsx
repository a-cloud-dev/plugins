import { Button, Dialog, List, ListItem, Row, SearchField, Spacer, Stack, useState, useT } from '@a-cloud/ui'
import type { Teller } from '../shared/act.ts'
import { colourOf } from '../shared/colours.ts'
import { fill } from '../shared/format.ts'
import type { Act, Frame, LabelRow } from '../shared/types.ts'
import { LabelDialog } from './LabelDialog.tsx'

type Props = { frame: Frame; labels: string[][]; run: (act: Act, value?: string, name?: string) => void; teller: Teller; here: string; onClose: () => void }

export function LabelPicker({ frame, labels, run, teller, here, onClose }: Props) {
  const t = useT()
  const [words, setWords] = useState('')
  const [isNew, setNew] = useState(false)
  const [ticks, setTicks] = useState<Record<string, boolean>>({})
  const holding = ({ keyword }: LabelRow) => labels.filter((held) => held.includes(keyword)).length
  const isHeld = (label: LabelRow) => labels.length > 0 && holding(label) === labels.length
  const isTicked = (label: LabelRow) => ticks[label.keyword] ?? isHeld(label)
  const tick = (label: LabelRow) => setTicks({ ...ticks, [label.keyword]: !isTicked(label) })
  const wanted = words.trim()
  const found = frame.labels.filter((label) => label.name.toLowerCase().includes(wanted.toLowerCase()))

  const finish = (made: LabelRow[] = []) => {
    const changed = frame.labels.filter((label) => isTicked(label) !== isHeld(label))
    const value = [...changed.map((label) => `${isTicked(label) ? '+' : '-'}${label.keyword}`), ...made.map((label) => `+${label.keyword}`)].join(' ')
    onClose()
    if (value !== '') run('label', value, [...changed, ...made][0]?.name)
  }
  const enter = () => {
    const [first] = found
    if (wanted === '') return finish()
    if (!first) return setNew(true)
    tick(first)
    setWords('')
  }

  if (isNew) return <LabelDialog start={found.length === 0 ? wanted : ''} labels={frame.labels} here={here} teller={teller} onClose={() => setNew(false)} onMade={(label) => finish([label])} />
  return (
    <Dialog title={t('act.label')} open onClose={() => finish()}>
      <Stack gap={3}>
        <SearchField label={t('label.find')} placeholder={t('label.find')} value={words} autoFocus wide onChange={setWords} onSubmit={enter} />
        <List label={t('nav.labels')} empty={t(wanted === '' ? 'label.none' : 'label.unknown')}>
          {found.map((label) => (
            <ListItem
              key={label.keyword}
              title={label.name}
              checked={isTicked(label)}
              meta={holding(label) > 0 && !isHeld(label) && ticks[label.keyword] === undefined ? fill(t('at.of'), { at: holding(label), all: labels.length }) : undefined}
              leading={[{ kind: 'tag', label: ' ', signal: colourOf(label.colour) }]}
              onCheck={() => tick(label)}
              onPress={() => tick(label)}
            />
          ))}
        </List>
        <Row gap={2}>
          <Button variant="text" onPress={() => setNew(true)}>{found.length === 0 && wanted !== '' ? fill(t('label.new.named'), { name: wanted }) : t('label.new')}</Button>
          <Spacer />
          <Button variant="filled" onPress={() => finish()}>{t('done')}</Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
