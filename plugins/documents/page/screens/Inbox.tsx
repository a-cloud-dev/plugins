import { Button, Dialog, Empty, Hotkey, ListColumn, SidePanel, Stack, Text, useEffect, useFormat, useNarrow, useState, useSurface, useT } from '@a-cloud/ui'
import { post, type Row, type Shelf } from '../generated.ts'
import { Chosen } from './Chosen.tsx'
import { About } from './Details.tsx'
import { Filters } from './Filters.tsx'
import { Paper } from './Paper.tsx'
import { Quick, type Quickly } from './Quick.tsx'
import { Rows } from './Rows.tsx'
import { useFields } from './said.ts'
import { useKeys } from './useKeys.ts'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'

type Shown = { shelf: Shelf; browsing: Browsing; queue: Queue }

const LOW = 420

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
  const { rows, state } = shelf
  const { open, setOpen } = browsing
  const row = rows.find(({ id }) => id === open)
  const first = rows[0]?.id
  useEffect(() => {
    if (!isNarrow && !row && first !== undefined) setOpen(first)
  }, [isNarrow, row === undefined, first])
  const keys = useKeys({ row, browsing, queue, surface, onQuick: setQuick })
  const about = row ? <About row={row} shelf={shelf} browsing={browsing} queue={queue} /> : null
  const paper = row ? <Paper row={row} next={queue.next} surface={surface} onKey={(pressed) => keys.find((key) => key.keys === pressed)?.press()} height={isNarrow ? LOW : 'fill'} /> : null
  return (
    <>
      <ListColumn label={t('show.open')} open={isNarrow && row !== undefined} onBack={() => setOpen(null)}>
        <Stack gap={2}>
          <Chosen shelf={shelf} browsing={browsing} queue={queue} resting={<Filters shelf={shelf} browsing={browsing} />} />
          <Rows shelf={shelf} browsing={browsing} tiles={false} />
          {state.open > 1 ? <Button variant="text" onPress={() => setClearing(true)}>{t('aside.all')}</Button> : null}
        </Stack>
      </ListColumn>
      {isNarrow ? <Stack gap={4}>{paper}{about}</Stack> : paper ?? <Empty icon="check" title={t('empty.open')} body={t('empty.open.text')} />}
      {row && !isNarrow ? <SidePanel label={titleOf(row)} linked>{about}</SidePanel> : null}
      {keys.map(({ keys: pressed, label, press }) => <Hotkey key={pressed} keys={pressed} label={label} group={t('keys.check')} onPress={press} />)}
      {row && quick ? <Quick key={`${row.id} ${quick}`} field={quick} row={row} shelf={shelf} browsing={browsing} onClose={() => setQuick(null)} /> : null}
      <AsideAll shelf={shelf} browsing={browsing} open={isClearing} onClose={() => setClearing(false)} />
    </>
  )
}
