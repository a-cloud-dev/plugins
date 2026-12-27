import { Button, FileField, FileLink, FilePicker, Form, IconButton, Image, Row, Select, Stack, Text, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { packAddress } from './address.ts'
import { post, remove } from './generated.ts'
import type { PartProps } from './issue.tsx'
import { dateTime, useText } from './model.ts'
import { useSure } from './sure.tsx'
import type { Detail } from './types.ts'

type Attached = Detail['attachments'][number]

const ORDERS = {
  added: (a: Attached, b: Attached) => b.createdAt - a.createdAt || b.id - a.id,
  name: (a: Attached, b: Attached) => a.name.localeCompare(b.name, undefined, { numeric: true }),
  size: (a: Attached, b: Attached) => b.size - a.size,
}

export type Order = keyof typeof ORDERS

export const sorted = (files: Attached[], order: Order): Attached[] => [...files].sort(ORDERS[order])

function sizeText(bytes: number): string {
  const kilo = bytes / 1024
  return kilo < 1024 ? `${Math.max(1, Math.round(kilo))} KB` : `${(kilo / 1024).toFixed(1)} MB`
}

function File({ file, tile, onRemove }: { file: Attached; tile: boolean; onRemove?: (() => void) | undefined }) {
  const t = useText()
  const about = [sizeText(file.size), file.addedBy ?? t('prj.deletedUser'), ...(tile ? [] : [dateTime(file.createdAt, t)])]
  const removing = onRemove ? <IconButton icon="close" label={`${t('prj.attachment.remove')}: ${file.name}`} onPress={onRemove} /> : null
  if (!tile) {
    return (
      <Row gap={2} align="between">
        <Row gap={2} wrap>
          <FileLink label={file.name} file={`file-${file.id}`} />
          <Text tone="muted" size="small">{about.join(' · ')}</Text>
        </Row>
        {removing}
      </Row>
    )
  }
  return (
    <Stack gap={1}>
      <Image file={`picture-${file.id}`} alt={file.name} />
      <Row gap={1} align="between">
        <FileLink label={file.name} file={`file-${file.id}`} />
        {removing}
      </Row>
      <Text tone="muted" size="small">{about.join(' · ')}</Text>
    </Stack>
  )
}

export function Files({ data, back, full, packed = false, adding, onAdding }: PartProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const { act, error } = useAct()
  const visit = useTurn()
  const { ask, question } = useSure()
  const [chosen, setChosen] = useState<string[]>([])
  const [failed, setFailed] = useState('')
  const [picking, setPicking] = useState(false)
  const [look, setLook] = useRemember(isNarrow ? 'list' : 'strip', 'files-look')
  const [order, setOrder] = useRemember('added', 'files-order')
  const { detail } = data
  const close = () => {
    setChosen([])
    onAdding(false)
  }
  const done = (errors: Record<string, string>) => {
    setFailed(Object.values(errors)[0] ?? '')
    if (Object.keys(errors).length === 0) close()
  }
  const send = async () => done(await visit('post', post(`/issues/${detail.issue.id}/attachments`), { back }, { files: chosen }))
  const fetchFrom = async (node: string) => done(await visit('post', post(`/issues/${detail.issue.id}/attachments/drive`), { node, back }))
  if (detail.attachments.length === 0 && !adding) return null
  const tile = look === 'strip'
  const files = sorted(detail.attachments, order as Order)
  const pictures = files.filter((file) => tile && file.preview)
  const shown = (file: Attached) => (
    <File key={file.id} file={file} tile={pictures.includes(file)} onRemove={detail.mayEdit ? () => ask({ title: `${t('prj.delete')}: ${file.name}`, run: () => void act('delete', remove(`/attachments/${file.id}`), { back }) }) : undefined} />
  )
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.attachments')}</Text>
        <Row gap={1}>
          {files.length > 1 ? <Select label={t('prj.attachments.order')} compact value={order} onChange={setOrder} options={[{ value: 'added', label: t('prj.attachments.order.added') }, { value: 'name', label: t('prj.attachments.order.name') }, { value: 'size', label: t('prj.attachments.order.size') }]} /> : null}
          {files.length > 0 ? <IconButton icon={tile ? 'list' : 'board'} label={t(tile ? 'prj.attachments.list' : 'prj.attachments.strip')} onPress={() => setLook(tile ? 'list' : 'strip')} /> : null}
          {files.length > 1 && !packed ? <IconButton icon="download" label={t('prj.attachments.all')} to={packAddress(detail.issue.key)} /> : null}
          {detail.mayEdit && !adding ? <IconButton icon="plus" label={t('prj.attachment.add')} onPress={() => onAdding(true)} /> : null}
        </Row>
      </Row>
      {packed ? <Row gap={2}><Text>{t('prj.export.ready')}</Text><FileLink label={`${detail.issue.key}.zip`} file="all-files" /></Row> : null}
      {error || failed ? <Text tone="danger">{error || failed}</Text> : null}
      {question}
      {pictures.length > 0 ? <Stack gap={3} columns={full ? 3 : 2}>{pictures.map(shown)}</Stack> : null}
      {files.filter((file) => !pictures.includes(file)).map(shown)}
      {detail.mayEdit && adding ? (
        <Form label={t('prj.attachment.add')} onSubmit={() => void send()}>
          <FileField label={t('prj.attachment.add')} multiple onChange={(picked) => setChosen(picked.map((file) => file.id))} />
          <Row gap={2}>
            <Button type="submit" variant="filled" disabled={chosen.length === 0}>{t('prj.attachment.send')}</Button>
            <Button onPress={() => setPicking(true)}>{t('prj.attachment.drive')}</Button>
            <Button variant="text" onPress={close}>{t('prj.cancel')}</Button>
          </Row>
          <FilePicker label={t('prj.attachment.drive')} open={picking} kind="file" onClose={() => setPicking(false)} onChoose={({ id }) => { setPicking(false); void fetchFrom(String(id)) }} />
        </Form>
      ) : null}
    </Stack>
  )
}
