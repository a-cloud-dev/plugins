import { Attachments, DropArea, FileField, FileLink, FilePicker, IconButton, Row, Stack, Text, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { packAddress } from './address.ts'
import { post, remove } from './generated.ts'
import type { IssueProps, PartProps } from './issue.tsx'
import { dateTime, useText } from './model.ts'
import { useSure } from './sure.tsx'

type Picked = { id: string }[]

export function AddFiles({ data, back }: Pick<IssueProps, 'data' | 'back'>) {
  const t = useText()
  const visit = useTurn()
  const [round, setRound] = useState(0)
  const [error, setError] = useState('')
  const { issue, mayEdit } = data.detail
  const send = async (picked: Picked) => {
    if (picked.length === 0) return
    const errors = await visit('post', post(`/issues/${issue.id}/attachments`), { back }, { files: picked.map((file) => file.id) })
    setError(Object.values(errors)[0] ?? '')
    setRound((rounds) => rounds + 1)
  }
  if (!mayEdit) return null
  return (
    <>
      <FileField key={round} label={t('prj.attachment.add')} multiple error={error || undefined} onChange={(picked) => void send(picked)} />
      <DropArea label={t('prj.attachment.add')} onDrop={(picked) => void send(picked)} />
    </>
  )
}

export function Files({ data, back, packed = false, adding, onAdding }: PartProps) {
  const t = useText()
  const { act, error } = useAct()
  const { ask, question } = useSure()
  const { attachments, issue, mayEdit } = data.detail
  const fetchFrom = (node: string) => {
    onAdding(false)
    void act('post', post(`/issues/${issue.id}/attachments/drive`), { node, back })
  }
  const files = attachments.toReversed().map((file) => ({
    id: String(file.id),
    name: file.name,
    size: file.size,
    type: file.mediaType,
    file: `file-${file.id}`,
    note: [file.addedBy ?? t('prj.deletedUser'), dateTime(file.createdAt, t)].join(' · '),
    ...(file.preview && { picture: `picture-${file.id}` }),
  }))
  const takeAway = (id: string) => ask({ title: `${t('prj.delete')}: ${files.find((file) => file.id === id)?.name ?? ''}`, run: () => void act('delete', remove(`/attachments/${Number(id)}`), { back }) })
  return (
    <>
      {mayEdit ? <FilePicker label={t('prj.attachment.drive')} open={adding} kind="file" onClose={() => onAdding(false)} onChoose={({ id }) => fetchFrom(String(id))} /> : null}
      {question}
      {error ? <Text tone="danger">{error}</Text> : null}
      {files.length === 0 ? null : (
        <Stack gap={2}>
          <Row gap={2} align="between">
            <Text>{t('prj.attachments')}</Text>
            {files.length > 1 && !packed ? <IconButton icon="download" label={t('prj.attachments.all')} to={packAddress(issue.key)} /> : null}
          </Row>
          {packed ? <Row gap={2}><Text>{t('prj.export.ready')}</Text><FileLink label={`${issue.key}.zip`} file="all-files" /></Row> : null}
          <Attachments label={t('prj.attachments')} files={files} onRemove={mayEdit ? takeAway : undefined} />
        </Stack>
      )}
    </>
  )
}
