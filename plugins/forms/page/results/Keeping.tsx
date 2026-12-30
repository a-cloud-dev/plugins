import { Button, Callout, FileLink, FilePicker, Menu, Row, Select, Stack, Switch, Text, useEffect, useFormat, useRemember, useState, useT, useVisit, type Act } from '@a-cloud/ui'
import { get, post, put, remove } from '../generated.ts'

export type Linked = { node: string; name: string; stale: boolean; missing: number }
export type Only = { item: string; is: string }
type Kept = { node: string; name: string; more: boolean }
type Wanted = 'xlsx' | 'csv' | 'table' | 'files'

const isWanted = (id: string): id is Wanted => ['xlsx', 'csv', 'table', 'files'].includes(id)

export function useKeeping(form: number, act: Act, linked: Linked | null, only: Only) {
  const [kept, setKept] = useState<(Kept & { what: Wanted }) | null>(null)
  const [wanted, setWanted] = useState<Wanted | null>(null)
  const [folder, setFolder] = useRemember<string>('', 'folder')
  const table = `/forms/${form}/table` as const
  const refresh = async (): Promise<void> => {
    const found = await act.ask<Kept | null>('put', put(table))
    if (found?.more) await refresh()
  }
  useEffect(() => {
    if (linked?.stale) void refresh()
  }, [linked?.stale])
  const save = async (what: Wanted, into: string) => {
    setWanted(null)
    const isTable = what === 'table' || what === 'files'
    const made = await (isTable ? act.ask<Kept>('post', post(table), { folder: into, files: what === 'files' }) : act.ask<Kept>('post', post(`/forms/${form}/save`), { folder: into, kind: what, ...only }))
    if (!made) return setWanted(folder === into ? what : null)
    setFolder(into)
    setKept({ ...made, what })
    if (made.more) await refresh()
  }
  const start = (what: Wanted) => (folder === '' ? setWanted(what) : void save(what, folder))
  const elsewhere = () => {
    if (kept) setWanted(kept.what)
    setKept(null)
  }
  return { kept, wanted, refresh, start, setWanted, save, elsewhere, close: () => setKept(null) }
}

type Keeping = ReturnType<typeof useKeeping>

export function SaveMenu({ form, act, keeping, only, hasFiles, isLinked }: { form: number; act: Act; keeping: Keeping; only: Only; hasFiles: boolean; isLinked: boolean }) {
  const t = useT()
  const visit = useVisit()
  const load = async (kind: string) => {
    const fits = await act.ask<boolean>('get', get(`/forms/${form}/export/fits`), only)
    if (fits) visit('get', get(`/forms/${form}/export`), { kind, ...only }, { download: 'export' })
  }
  const choose = (id: string) => {
    const [way, what = ''] = id.split('.')
    if (way === 'load') return void load(what)
    if (isWanted(what)) keeping.start(what)
  }
  const items = [
    { id: 'load.xlsx', label: t('keep.load.xlsx') },
    { id: 'load.csv', label: t('keep.load.csv') },
    { id: 'into.xlsx', label: t('keep.into.xlsx'), separator: true },
    { id: 'into.csv', label: t('keep.into.csv') },
    ...(isLinked ? [] : [{ id: 'into.table', label: t('keep.table') }]),
    ...(hasFiles && !isLinked ? [{ id: 'into.files', label: t('keep.files') }] : []),
  ]
  return (
    <>
      <Menu label={t('results.save')} items={items} onChoose={choose} />
      <FilePicker label={t('keep.where')} kind="folder" write="needed" open={keeping.wanted !== null} onClose={() => keeping.setWanted(null)} onChoose={({ id }) => (keeping.wanted ? void keeping.save(keeping.wanted, String(id)) : undefined)} />
    </>
  )
}

export function KeptNote({ keeping }: { keeping: Keeping }) {
  const t = useT()
  const { fill } = useFormat()
  const { kept } = keeping
  if (kept === null) return null
  return (
    <Callout tone="success" title={fill('keep.done', { name: kept.name })}>
      <Row gap={2} wrap>
        <FileLink node={Number(kept.node)} label={t('keep.open')} name={kept.name} />
        <Button variant="text" onPress={keeping.elsewhere}>{t('keep.elsewhere')}</Button>
        <Button variant="text" onPress={keeping.close}>{t('close')}</Button>
      </Row>
    </Callout>
  )
}

export function LinkedTable({ form, linked, keeping, act }: { form: number; linked: Linked; keeping: Keeping; act: Act }) {
  const t = useT()
  const { many } = useFormat()
  return (
    <Stack gap={2}>
      <Row gap={2} wrap>
        <FileLink node={Number(linked.node)} label={linked.name} name={linked.name} />
        <Button variant="text" onPress={() => void act.run('delete', remove(`/forms/${form}/table`))}>{t('keep.leave')}</Button>
      </Row>
      <Text tone="muted" size="small">{t('keep.table.told')}</Text>
      {linked.missing === 0 ? null : (
        <Callout tone="warning">
          <Stack gap={2}>
            <Text>{many('keep.missing', linked.missing)}</Text>
            <Row><Button variant="outlined" disabled={act.busy} onPress={() => void keeping.refresh()}>{t('keep.again')}</Button></Row>
          </Stack>
        </Callout>
      )}
    </Stack>
  )
}

export function Telling({ form, names, tell, act }: { form: number; names: boolean; tell: string; act: Act }) {
  const t = useT()
  const set = (next: string) => void act.run('put', put(`/forms/${form}/tell`), { tell: next })
  if (!names) {
    return (
      <Stack gap={1}>
        <Switch label={t('tell.daily')} checked={tell === 'daily'} onChange={(on) => set(on ? 'daily' : '')} />
        <Text tone="muted" size="small">{t('tell.nameless')}</Text>
      </Stack>
    )
  }
  return <Select label={t('tell')} value={tell} options={[{ value: '', label: t('tell.never') }, { value: 'each', label: t('tell.each') }, { value: 'daily', label: t('tell.daily.short') }]} onChange={set} />
}
