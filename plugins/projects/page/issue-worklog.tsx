import { Button, Dialog, Form, IconButton, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post, remove } from './generated.ts'
import { minutesText, parseMinutes, ROLE, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'

const EMPTY = { time: '', date: '', note: '' }

export function Worklog({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, project } = data
  const [open, setOpen] = useState(false)
  const [draft, setDraft] = useState(EMPTY)
  const minutes = parseMinutes(draft.time)
  const submit = async () => {
    if (!minutes) return
    const entry = { minutes, workedOn: draft.date.trim() || null, note: draft.note }
    if (await act('post', post(`/issues/${detail.issue.id}/worklogs`), { entry, back })) {
      setDraft(EMPTY)
      setOpen(false)
    }
  }
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.worklog.title')}</Text>
        {detail.timeSpent > 0 ? <Text tone="muted">{t('prj.worklog.logged', { time: minutesText(detail.timeSpent) })}</Text> : null}
        {detail.mayEdit ? <Button variant="text" onPress={() => setOpen(true)}>{t('prj.worklog.add')}</Button> : null}
      </Row>
      {detail.worklogs.length === 0 ? <Text tone="muted">{t('prj.worklog.none')}</Text> : null}
      {detail.worklogs.map((entry) => (
        <Row key={entry.id} gap={2} align="between">
          <Row gap={2} wrap>
            <Text>{minutesText(entry.minutes)}</Text>
            <Text tone="muted">{`${entry.userName ?? t('prj.deletedUser')} · ${entry.workedOn}`}</Text>
            {entry.note ? <Text>{entry.note}</Text> : null}
          </Row>
          {project.role >= ROLE.member ? <IconButton icon="trash" label={`${t('prj.worklog.delete')}: ${entry.workedOn}`} onPress={() => void act('delete', remove(`/worklogs/${entry.id}`), { back })} /> : null}
        </Row>
      ))}
      {error ? <Text tone="danger">{error}</Text> : null}
      <Dialog title={t('prj.worklog.add')} open={open} onClose={() => setOpen(false)}>
        <Form error={error} onSubmit={() => void submit()}>
          <TextField label={t('prj.worklog.time')} required value={draft.time} onChange={(time) => setDraft({ ...draft, time })} />
          <TextField label={`${t('prj.worklog.date')} (YYYY-MM-DD)`} value={draft.date} onChange={(date) => setDraft({ ...draft, date })} />
          <TextField label={t('prj.worklog.note')} value={draft.note} onChange={(note) => setDraft({ ...draft, note })} />
          <Button type="submit" variant="filled" disabled={!minutes}>{t('prj.worklog.add')}</Button>
        </Form>
      </Dialog>
    </Stack>
  )
}
