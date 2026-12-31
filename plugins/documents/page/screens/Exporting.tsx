import { Checkbox, Dialog, FileLink, Select, Stack, Text, useEffect, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import { get, type Shelf } from '../generated.ts'
import type { Weight } from './known.ts'
import type { Browsing } from './useShelf.ts'

export function Exporting({ ids, shelf, browsing, onClose }: { ids: number[]; shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { fill, size } = useFormat()
  const visit = useVisit()
  const [isAll, setAll] = useState(false)
  const [files, setFiles] = useState(true)
  const [weight, setWeight] = useState<Weight | null>(null)
  const [isLate, setLate] = useState(false)
  const { wanted, total } = shelf
  const asked = { wanted: JSON.stringify(wanted), files: String(files), ...(isAll ? {} : { ids: ids.join(',') }) }
  useEffect(() => {
    let isLast = true
    setWeight(null)
    void browsing.act.ask<Weight>('get', get('/exports/size'), asked).then((next) => {
      if (isLast && next) setWeight(next)
    })
    return () => {
      isLast = false
    }
  }, [isAll, files])
  const give = async () => {
    const errors = await visit('get', get('/exports'), asked, { download: 'export' })
    if (errors.download === 'late') return setLate(true)
    if (Object.keys(errors).length > 0) return browsing.act.say(t('export.failed'))
    onClose()
  }
  const facts = weight ? { count: String(weight.count), size: size(weight.bytes) } : null
  const isMany = weight !== null && !weight.fits && weight.most === 2000
  if (isLate) {
    return (
      <Dialog title={t('export')} open onClose={onClose}>
        <Stack gap={3}>
          <Text>{t('export.ready')}</Text>
          <FileLink file="export" label={t('export.get')} variant="filled" />
        </Stack>
      </Dialog>
    )
  }
  return (
    <Dialog title={t('export')} open onClose={onClose} confirm={{ label: t('export.get'), disabled: !weight?.fits }} onConfirm={() => void give()}>
      <Stack gap={3}>
        <Text>{t('export.text')}</Text>
        {total > ids.length ? <Select label={t('export.what')} value={isAll ? 'all' : 'chosen'} options={[{ value: 'chosen', label: fill('export.chosen', { count: String(ids.length) }) }, { value: 'all', label: fill('export.all', { count: String(total) }) }]} onChange={(next) => setAll(next === 'all')} /> : null}
        <Checkbox label={t('export.files')} checked={files} onChange={setFiles} />
        {facts && weight ? <Text tone={weight.fits ? 'muted' : 'danger'}>{weight.fits ? fill(files ? 'export.size' : 'export.count', facts) : isMany ? t('export.many') : fill('export.large', { ...facts, most: size(weight.most) })}</Text> : null}
      </Stack>
    </Dialog>
  )
}
