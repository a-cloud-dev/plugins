import { Checkbox, Dialog, FileLink, ProgressBar, Select, Stack, Text, useEffect, useFormat, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { get, post, type Shelf } from '../generated.ts'
import type { Weight } from './known.ts'
import type { Browsing } from './useShelf.ts'

const MOST = 2000

type Making = 'asking' | 'making' | 'ready' | 'late' | 'failed'

export function Exporting({ ids, shelf, browsing, onClose }: { ids: number[]; shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { fill, size } = useFormat()
  const visit = useVisit()
  const [isAll, setAll] = useState(false)
  const [files, setFiles] = useState(true)
  const [weight, setWeight] = useState<Weight | null>(null)
  const [making, setMaking] = useState<Making>('asking')
  const [parts, setParts] = useState<number[]>([])
  const isOpen = useRef(true)
  const { wanted, total } = shelf
  const asked = { wanted: JSON.stringify(wanted), files: String(files), ...(isAll ? {} : { ids: ids.join(',') }) }
  useEffect(() => {
    isOpen.current = true
    return () => {
      isOpen.current = false
    }
  }, [])
  useEffect(() => {
    let isLast = true
    setWeight(null)
    setMaking('asking')
    void browsing.act.ask<Weight>('get', get('/exports/size'), asked).then((next) => {
      if (isLast && next) setWeight(next)
    })
    return () => {
      isLast = false
    }
  }, [isAll, files])
  const save = async (made: number[]) => {
    setMaking('making')
    const errors = await visit('get', get('/exports'), { ...asked, ...(made.length > 0 ? { parts: made.join(',') } : {}) }, { download: 'export' })
    if (errors.download === 'late') return setMaking('late')
    if (Object.keys(errors).length > 0) return setMaking('failed')
    onClose()
  }
  const gather = async (wantedParts: number[][]) => {
    const made: number[] = []
    setParts([])
    setMaking('making')
    for (const part of wantedParts) {
      const id = await browsing.act.ask<number>('post', post('/exports/parts'), { wanted: asked.wanted, files: true, ids: part.join(',') })
      if (!isOpen.current) return
      if (id === undefined) return setMaking('failed')
      made.push(id)
      setParts([...made])
    }
    setMaking('ready')
  }
  const all = weight?.parts ?? []
  const start = () => void (making === 'ready' ? save(parts) : all.length > 1 ? gather(all) : save([]))
  const facts = weight ? { count: String(weight.count), size: size(weight.bytes) } : null
  const tooMuch = weight?.wordy ? t('export.wordy') : weight !== null && weight.most === MOST ? t('export.many') : fill('export.large', { ...facts, most: size(weight?.most ?? 0) })
  const done = all.slice(0, parts.length).flat().length
  const said = making === 'making' && all.length > 1 ? fill('export.making', { done: String(done), count: String(weight?.count ?? 0) }) : ''
  if (making === 'late') {
    return (
      <Dialog title={t('export')} open onClose={onClose}>
        <Stack gap={3}>
          <Text>{t('export.ready')}</Text>
          <FileLink file="export" label={t('export.save')} variant="filled" />
        </Stack>
      </Dialog>
    )
  }
  return (
    <Dialog title={t('export')} open onClose={onClose} confirm={{ label: t(making === 'ready' ? 'export.save' : 'export.get'), disabled: !weight?.fits || making === 'making' }} onConfirm={start}>
      <Stack gap={3}>
        <Text>{t('export.text')}</Text>
        {total > ids.length ? <Select label={t('export.what')} disabled={making === 'making'} value={isAll ? 'all' : 'chosen'} options={[{ value: 'chosen', label: fill('export.chosen', { count: String(ids.length) }) }, { value: 'all', label: fill('export.all', { count: String(total) }) }]} onChange={(next) => setAll(next === 'all')} /> : null}
        <Checkbox label={t('export.files')} disabled={making === 'making'} checked={files} onChange={setFiles} />
        {facts && weight ? <Text tone={weight.fits ? 'muted' : 'danger'}>{weight.fits ? fill(files ? 'export.size' : 'export.count', facts) : tooMuch}</Text> : null}
        {said ? <Text size="small">{said}</Text> : null}
        {said ? <ProgressBar label={said} value={done / Math.max(weight?.count ?? 0, 1)} /> : null}
        {making === 'ready' ? <Text>{t('export.ready')}</Text> : null}
        {making === 'failed' ? <Text tone="danger">{t('export.failed')}</Text> : null}
      </Stack>
    </Dialog>
  )
}
