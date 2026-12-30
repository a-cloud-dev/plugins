import { Button, Dialog, Empty, Hotkey, ListColumn, Row as Line, SidePanel, Spacer, Stack, Text, useEffect, useFormat, useNarrow, useState, useSurface, useT } from '@a-cloud/ui'
import { post, type Row, type Shelf } from '../generated.ts'
import { Chosen } from './Chosen.tsx'
import { About } from './Details.tsx'
import { Filters } from './Filters.tsx'
import { Paper } from './Paper.tsx'
import { Quick, type Quickly } from './Quick.tsx'
import { Rows } from './Rows.tsx'
import { useFields, useMoney } from './said.ts'
import { useKeys } from './useKeys.ts'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'

type Shown = { shelf: Shelf; browsing: Browsing; queue: Queue }

function Bar({ row, shelf, queue, onFields }: { row: Row; shelf: Shelf; queue: Queue; onFields: () => void }) {
  const t = useT()
  const { when } = useFormat()
  const money = useMoney()
  const { linesOf } = useFields(shelf)
  const said = [linesOf(row)[1], row.about.dated ? when(row.date, 'date') : '', money(row)].filter(Boolean).join(' · ')
  return (
    <Line gap={2}>
      <Spacer />
      <Stack gap={2}>
        <Stack gap={0}>
          <Text>{linesOf(row)[0]}</Text>
          <Text tone="muted">{said}</Text>
        </Stack>
        <Line gap={2}>
          <Button variant="filled" onPress={() => void queue.confirm([row.id])}>{t('confirm')}</Button>
          <Button onPress={() => void queue.setAside([row.id])}>{t('aside')}</Button>
          <Button variant="text" onPress={onFields}>{t('fields')}</Button>
        </Line>
        <Stack gap={0}>{null}</Stack>
      </Stack>
      <Spacer />
    </Line>
  )
}

function AsideAll({ shelf, browsing, open, onClose }: Omit<Shown, 'queue'> & { open: boolean; onClose: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const setAside = async () => {
    onClose()
    await browsing.act.run('post', post('/aside'), { on: true })
  }
  return (
    <Dialog title={t('aside.all')} open={open} onClose={onClose} confirm={{ label: t('aside.all') }} onConfirm={() => void setAside()}>
      <Text>{fill('aside.all.text', { count: String(shelf.state.open) })}</Text>
    </Dialog>
  )
}

export function Inbox({ shelf, browsing, queue }: Shown) {
  const t = useT()
  const isNarrow = useNarrow()
  const surface = useSurface()
  const { titleOf } = useFields(shelf)
  const [quick, setQuick] = useState<Quickly | null>(null)
  const [isClearing, setClearing] = useState(false)
  const [isChanging, setChanging] = useState(false)
  const { rows, state } = shelf
  const { open, setOpen } = browsing
  const row = rows.find(({ id }) => id === open)
  const first = rows[0]?.id
  useEffect(() => {
    if (!isNarrow && !row && first !== undefined) setOpen(first)
  }, [isNarrow, row === undefined, first])
  const keys = useKeys({ row, browsing, queue, surface, onQuick: setQuick })
  const about = row ? <About row={row} shelf={shelf} browsing={browsing} queue={queue} /> : null
  const paper = row ? <Paper row={row} browsing={browsing} next={queue.next} surface={surface} onKey={(pressed) => keys.find((key) => key.keys === pressed)?.press()} height="fill" /> : null
  return (
    <>
      <ListColumn label={t('show.open')} open={isNarrow && row !== undefined} onBack={() => setOpen(null)}>
        <Stack gap={2}>
          <Chosen shelf={shelf} browsing={browsing} queue={queue} resting={<Filters shelf={shelf} browsing={browsing} />} />
          <Rows shelf={shelf} browsing={browsing} tiles={false} />
          {state.open > 1 ? <Button variant="text" onPress={() => setClearing(true)}>{t('aside.all')}</Button> : null}
        </Stack>
      </ListColumn>
      {paper ?? (isNarrow ? null : <Empty icon="check" title={t('empty.open')} body={t('empty.open.text')} />)}
      {isNarrow && row ? <Bar row={row} shelf={shelf} queue={queue} onFields={() => setChanging(true)} /> : null}
      {row && !isNarrow ? <SidePanel label={titleOf(row)} linked>{about}</SidePanel> : null}
      {row && isNarrow && isChanging ? <SidePanel label={titleOf(row)} onClose={() => setChanging(false)}>{about}</SidePanel> : null}
      {keys.map(({ keys: pressed, label, press }) => <Hotkey key={pressed} keys={pressed} label={label} group={t('keys.check')} onPress={press} />)}
      {row && quick ? <Quick key={`${row.id} ${quick}`} field={quick} row={row} shelf={shelf} browsing={browsing} onClose={() => setQuick(null)} /> : null}
      <AsideAll shelf={shelf} browsing={browsing} open={isClearing} onClose={() => setClearing(false)} />
    </>
  )
}
