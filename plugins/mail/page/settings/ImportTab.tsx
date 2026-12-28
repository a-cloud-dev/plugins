import { Button, Checkbox, ProgressBar, Row, Section, Select, Spacer, Stack, Surface, Text, useState, useSurface, useT } from '@a-cloud/ui'
import type { BringData, Sent } from '../../surface/bring/types.ts'
import { post, remove } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, many, short } from '../shared/format.ts'
import { placePath } from '../shared/paths.ts'
import type { ImportRow } from '../shared/types.ts'
import { useGoing } from '../shared/visit.ts'
import type { TabProps } from './tab.ts'

const HEIGHT = 96
const HALTED = ['stopped', 'full']

function told(t: ReturnType<typeof useT>, row: ImportRow, isActive: boolean): string {
  if (HALTED.includes(row.state)) return t(`import.${row.state}`)
  const parts = [many(t, 'import.added', row.added)]
  if (row.known > 0) parts.push(many(t, 'import.known', row.known))
  if (row.broken > 0) parts.push(many(t, 'import.broken', row.broken))
  if (row.state === 'done') parts.push(short(t, row.made_at))
  else if (!row.last) parts.push(t(isActive ? 'import.stay' : 'import.wanting'))
  return parts.join(' · ')
}

function One({ row, isActive, teller, here, onDrop }: Pick<TabProps, 'teller' | 'here'> & { row: ImportRow; isActive: boolean; onDrop: () => void }) {
  const t = useT()
  const visit = useGoing()
  const isOver = row.state === 'done'
  const isHalted = HALTED.includes(row.state)
  return (
    <Stack gap={1}>
      <Row gap={3} wrap>
        <Stack gap={0}>
          <Text>{row.name}</Text>
          <Text tone={isHalted ? 'danger' : 'muted'} size="small">{told(t, row, isActive)}</Text>
        </Stack>
        <Spacer />
        {isHalted ? <Button variant="outlined" onPress={() => void teller.run('post', post(`/imports/${row.id}/again`), {}, here)}>{t('import.again')}</Button> : null}
        {isOver && row.added > 0 ? <Button variant="outlined" onPress={() => void visit('get', placePath('all'))}>{t('import.show')}</Button> : null}
        <Button variant="text" onPress={() => (isOver ? void teller.run('delete', remove(`/imports/${row.id}`), {}, here) : onDrop())}>{t(isOver ? 'import.forget' : 'import.stop')}</Button>
      </Row>
      {isOver ? null : <ProgressBar label={fill(t('import.running'), { name: row.name })} value={row.part / 100} />}
    </Stack>
  )
}

export function ImportTab({ view, teller, here }: TabProps) {
  const t = useT()
  const surface = useSurface()
  const [target, setTarget] = useState('archive')
  const [label, setLabel] = useState(false)
  const [active, setActive] = useState<number | null>(null)
  const [asked, setAsked] = useState<ImportRow | null>(null)
  const take = async ({ import: id, name, size, start, last, file }: Sent) => {
    const files = [file]
    const answer = id === null ? await teller.ask<{ id: number }>('post', post('/imports'), { name, size, last, inbox: target === 'inbox', label }, { files }) : (await teller.ask('post', post(`/imports/${id}/piece`), { start, last }, { files })) && { id }
    surface.send(answer ? 'taken' : 'refused', answer ? answer.id : null)
    if (answer) await teller.reload(here)
  }
  const data: BringData = {
    words: { choose: t('import.choose'), drop: t('import.drop'), large: t('import.large'), failed: t('import.failed') },
    imports: view.imports.map(({ id, name, size, before, state }) => ({ id, name, size, before, state })),
  }
  return (
    <>
      <Section title={t('import.title')} hint={t('import.why')}>
        <Stack gap={3}>
          <Select label={t('import.target')} value={target} options={['archive', 'inbox'].map((value) => ({ value, label: t(`import.to.${value}`) }))} onChange={setTarget} />
          <Checkbox label={t('import.label')} checked={label} onChange={setLabel} />
          <Surface name="bring" label={t('import.choose')} surface={surface} data={data} height={HEIGHT} onMessage={({ type, data: sent }) => (type === 'active' ? setActive(sent as number | null) : void take(sent as Sent))} />
          <Text tone="muted" size="small">{t('import.note')}</Text>
        </Stack>
      </Section>
      {view.imports.length === 0 ? null : (
        <Section title={t('import.list')}>
          <Stack gap={4}>
            {view.imports.map((row) => <One key={row.id} row={row} isActive={row.id === active} teller={teller} here={here} onDrop={() => setAsked(row)} />)}
          </Stack>
        </Section>
      )}
      {asked ? <Confirm title={t('import.stop.ask')} why={t('import.stop.why')} onClose={() => setAsked(null)} onYes={() => void teller.run('delete', remove(`/imports/${asked.id}`), {}, here)} /> : null}
    </>
  )
}
