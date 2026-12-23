import { Button, Callout, Dialog, FileField, FileLink, Form, IconButton, Image, List, ListItem, ProgressBar, Row, Select, Stack, Text, TextField, useEffect, useForm, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import { get, post, remove } from './generated.ts'
import { LINK_KINDS, typeMark, useText } from './model.ts'
import type { IssueProps, PartProps } from './issue.tsx'

export function Subtasks({ data, onSubtask }: IssueProps) {
  const t = useText()
  const { detail, config, project } = data
  const done = detail.subtasks.filter((issue) => issue.resolved).length
  const total = detail.subtasks.length
  const level = config.types.find((type) => type.id === detail.issue.typeId)?.level ?? 1
  const canAdd = detail.mayEdit && config.types.some((type) => type.level === level + 1)
  if (total === 0) return null
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.subtasks')}</Text>
        {canAdd ? <IconButton icon="plus" label={t('prj.subtask.add')} onPress={() => onSubtask({ parent: detail.issue.id, childLevel: level + 1 })} /> : null}
      </Row>
      {total > 0 ? <ProgressBar value={done / total} label={t('prj.release.progress', { done, total })} /> : null}
      <List label={t('prj.subtasks')}>
        {detail.subtasks.map((issue) => (
          <ListItem
            key={issue.id}
            title={issue.summary.slice(0, 500)}
            struck={issue.resolved}
            meta={config.statuses.find((status) => status.id === issue.statusId)?.name}
            leading={[typeMark(config.types.find((type) => type.id === issue.typeId)), { kind: 'text', text: issue.key, tone: 'muted' }]}
            to={get(`/${project.key}/issues/${issue.key}`)}
          />
        ))}
      </List>
    </Stack>
  )
}

export function Links({ data, back, adding, onAdding }: PartProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail } = data
  const form = useForm({ kind: 'relates', issue: '', back })
  useEffect(() => { if (adding) form.setData({ back }) }, [adding, back])
  const submit = () => form.post(post(`/issues/${detail.issue.id}/links`), { onSuccess: () => { form.reset(); onAdding(false) } })
  if (detail.links.length === 0 && !adding) return null
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.links')}</Text>
        {detail.mayEdit ? <IconButton icon="plus" label={t('prj.link.add')} onPress={() => onAdding(true)} /> : null}
      </Row>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <List label={t('prj.links')}>
        {detail.links.map((link) => (
          <ListItem
            key={link.id}
            title={link.otherSummary.slice(0, 500)}
            struck={link.otherResolved}
            to={issueAddress(link.other.replace(/-\d+$/, ''), link.other)}
            leading={[{ kind: 'text', text: t(`prj.link.${link.kind}${link.outward ? '' : '.in'}`), tone: 'muted' }, { kind: 'text', text: link.other }]}
            actions={detail.mayEdit ? [{ id: 'remove', icon: 'close', label: `${t('prj.link.remove')}: ${link.other}` }] : undefined}
            onAction={() => void act('delete', remove(`/links/${link.id}`), { back })}
          />
        ))}
      </List>
      <Dialog title={t('prj.link.add')} open={adding} onClose={() => onAdding(false)}>
        <Form error={form.error} onSubmit={submit}>
          <Select label={t('prj.link.kind')} value={form.data.kind} options={LINK_KINDS.map((kind) => ({ value: kind, label: t(`prj.link.${kind}`) }))} onChange={(kind) => form.setData({ kind })} />
          <TextField label={t('prj.link.issue')} required autoFocus value={form.data.issue} error={form.errors.issue} onChange={(issue) => form.setData({ issue: issue.toUpperCase() })} />
          <Button type="submit" variant="filled" disabled={form.processing}>{t('prj.add')}</Button>
        </Form>
      </Dialog>
    </Stack>
  )
}

function sizeText(bytes: number): string {
  const kilo = bytes / 1024
  return kilo < 1024 ? `${Math.max(1, Math.round(kilo))} KB` : `${(kilo / 1024).toFixed(1)} MB`
}

export function Files({ data, back, adding, onAdding }: PartProps) {
  const t = useText()
  const { act, error } = useAct()
  const visit = useTurn()
  const [round, setRound] = useState(0)
  const [failed, setFailed] = useState('')
  const { detail } = data
  const send = async (files: string[]) => {
    const errors = await visit('post', post(`/issues/${detail.issue.id}/attachments`), { back }, { files })
    setFailed(Object.values(errors)[0] ?? '')
    setRound(round + 1)
    if (Object.keys(errors).length === 0) onAdding(false)
  }
  if (detail.attachments.length === 0 && !adding) return null
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.attachments')}</Text>
        {detail.mayEdit && !adding ? <IconButton icon="plus" label={t('prj.attachment.add')} onPress={() => onAdding(true)} /> : null}
      </Row>
      {error || failed ? <Text tone="danger">{error || failed}</Text> : null}
      {detail.attachments.map((file) => (
        <Stack key={file.id} gap={1}>
          <Row gap={2} align="between">
            <Row gap={2}>
              <FileLink label={file.name} file={`file-${file.id}`} />
              <Text tone="muted" size="small">{`${sizeText(file.size)} · ${file.addedBy ?? t('prj.deletedUser')}`}</Text>
            </Row>
            {detail.mayEdit ? <IconButton icon="close" label={`${t('prj.attachment.remove')}: ${file.name}`} onPress={() => void act('delete', remove(`/attachments/${file.id}`), { back })} /> : null}
          </Row>
          {file.preview ? <Image file={`picture-${file.id}`} alt={file.name} /> : null}
        </Stack>
      ))}
      {detail.mayEdit && adding ? <FileField key={round} label={t('prj.attachment.add')} multiple onChange={(files) => { if (files.length > 0) void send(files.map((file) => file.id)) }} /> : null}
    </Stack>
  )
}
