import { Button, Checkbox, FileField, ProgressBar, Row, Section, Select, Spacer, Stack, Text, useState, useT } from '@a-cloud/ui'
import { post, remove } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, many, short } from '../shared/format.ts'
import type { ImportRow } from '../shared/types.ts'
import type { TabProps } from './tab.ts'

function told(t: ReturnType<typeof useT>, row: ImportRow): string {
  const parts = [many(t, 'import.added', row.added)]
  if (row.known > 0) parts.push(many(t, 'import.known', row.known))
  if (row.broken > 0) parts.push(many(t, 'import.broken', row.broken))
  return [...parts, short(t, row.made_at)].join(' · ')
}

function One({ row, teller, here, onDrop }: Pick<TabProps, 'teller' | 'here'> & { row: ImportRow; onDrop: () => void }) {
  const t = useT()
  const forget = () => teller.run('delete', remove(`/imports/${row.id}`), {}, here)
  return (
    <Stack gap={1}>
      <Row gap={3}>
        <Stack gap={0}>
          <Text>{row.name}</Text>
          <Text tone={row.state === 'stopped' ? 'danger' : 'muted'} size="small">{row.state === 'stopped' ? t('import.stopped') : told(t, row)}</Text>
        </Stack>
        <Spacer />
        {row.state === 'stopped' ? <Button variant="outlined" onPress={() => void teller.run('post', post(`/imports/${row.id}/again`), {}, here)}>{t('import.again')}</Button> : null}
        <Button variant="text" onPress={() => (row.state === 'done' ? void forget() : onDrop())}>{t(row.state === 'done' ? 'import.forget' : 'import.stop')}</Button>
      </Row>
      {row.state === 'running' ? <ProgressBar label={fill(t('import.running'), { name: row.name })} value={row.part / 100} /> : null}
    </Stack>
  )
}

export function ImportTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [target, setTarget] = useState('archive')
  const [label, setLabel] = useState(false)
  const [round, setRound] = useState(0)
  const [asked, setAsked] = useState<ImportRow | null>(null)
  const start = async (files: string[]) => {
    if (files.length === 0) return
    if ((await teller.ask('post', post('/imports'), { inbox: target === 'inbox', label }, { files })) !== null) await teller.reload(here)
    setRound((held) => held + 1)
  }
  return (
    <>
      <Section title={t('import.title')} hint={t('import.why')}>
        <Stack gap={3}>
          <Select label={t('import.target')} value={target} options={['archive', 'inbox'].map((value) => ({ value, label: t(`import.to.${value}`) }))} onChange={setTarget} />
          <Checkbox label={t('import.label')} checked={label} onChange={setLabel} />
          <FileField key={`import-${round}`} label={t('import.files')} accept=".mbox,.eml,application/mbox,message/rfc822" multiple disabled={teller.busy} onChange={(files) => void start(files.map((file) => file.id))} />
          <Text tone="muted" size="small">{t('import.note')}</Text>
        </Stack>
      </Section>
      {view.imports.length === 0 ? null : (
        <Section title={t('import.list')}>
          <Stack gap={4}>
            {view.imports.map((row) => <One key={row.id} row={row} teller={teller} here={here} onDrop={() => setAsked(row)} />)}
          </Stack>
        </Section>
      )}
      {asked ? <Confirm title={t('import.stop.ask')} why={t('import.stop.why')} onClose={() => setAsked(null)} onYes={() => void teller.run('delete', remove(`/imports/${asked.id}`), {}, here)} /> : null}
    </>
  )
}
