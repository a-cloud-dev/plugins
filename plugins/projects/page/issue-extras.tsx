import { Button, Dialog, Form, IconButton, List, ListItem, ProgressBar, Row, Select, Stack, Text, TextField, useForm, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { get, post, remove } from './generated.ts'
import { LINK_KINDS, typeMark, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'

function Subtasks({ data, onSubtask }: IssueProps) {
  const t = useText()
  const { detail, config, project } = data
  const done = detail.subtasks.filter((issue) => issue.resolved).length
  const total = detail.subtasks.length
  const level = config.types.find((type) => type.id === detail.issue.typeId)?.level ?? 1
  const canAdd = detail.mayEdit && config.types.some((type) => type.level === level + 1)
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

function Links({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail } = data
  const [adding, setAdding] = useState(false)
  const form = useForm({ kind: 'relates', issue: '', back })
  const submit = () => form.post(post(`/issues/${detail.issue.id}/links`), { onSuccess: () => { form.reset(); setAdding(false) } })
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.links')}</Text>
        {detail.mayEdit ? <IconButton icon="plus" label={t('prj.link.add')} onPress={() => { form.setData({ back }); setAdding(true) }} /> : null}
      </Row>
      {error ? <Text tone="danger">{error}</Text> : null}
      {detail.links.length === 0 ? <Text tone="muted">{t('prj.link.none')}</Text> : null}
      {detail.links.map((link) => (
        <Row key={link.id} gap={2} align="between">
          <Row gap={2} wrap>
            <Text tone="muted">{t(`prj.link.${link.kind}${link.outward ? '' : '.in'}`)}</Text>
            <Text struck={link.otherResolved}>{`${link.other} ${link.otherSummary}`}</Text>
          </Row>
          {detail.mayEdit ? <IconButton icon="close" label={`${t('prj.link.remove')}: ${link.other}`} onPress={() => void act('delete', remove(`/links/${link.id}`), { back })} /> : null}
        </Row>
      ))}
      <Dialog title={t('prj.link.add')} open={adding} onClose={() => setAdding(false)}>
        <Form error={form.error} onSubmit={submit}>
          <Select label={t('prj.link.kind')} value={form.data.kind} options={LINK_KINDS.map((kind) => ({ value: kind, label: t(`prj.link.${kind}`) }))} onChange={(kind) => form.setData({ kind })} />
          <TextField label={t('prj.link.issue')} required value={form.data.issue} error={form.errors.issue} onChange={(issue) => form.setData({ issue: issue.toUpperCase() })} />
          <Button type="submit" variant="filled" disabled={form.processing}>{t('prj.add')}</Button>
        </Form>
      </Dialog>
    </Stack>
  )
}

function Files({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail } = data
  return (
    <Stack gap={2}>
      <Text>{t('prj.attachments')}</Text>
      {error ? <Text tone="danger">{error}</Text> : null}
      {detail.attachments.length === 0 ? <Text tone="muted">{t('prj.attachment.none')}</Text> : null}
      {detail.attachments.map((file) => (
        <Row key={file.id} gap={2} align="between">
          <Text tone={file.accessible ? undefined : 'muted'}>{file.name ?? t('prj.attachment.hidden')}</Text>
          {detail.mayEdit ? <IconButton icon="close" label={`${t('prj.attachment.remove')}: ${file.name ?? file.id}`} onPress={() => void act('delete', remove(`/attachments/${file.id}`), { back })} /> : null}
        </Row>
      ))}
    </Stack>
  )
}

export function Extras(props: IssueProps) {
  return (
    <Stack gap={4}>
      <Subtasks {...props} />
      <Links {...props} />
      <Files {...props} />
    </Stack>
  )
}
