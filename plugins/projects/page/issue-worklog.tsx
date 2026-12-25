import { Button, Callout, DateField, Dialog, Form, List, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct } from './act.ts'
import { ListItem } from './fitting.tsx'
import { IssueSearch } from './issue-search.tsx'
import { post, remove } from './generated.ts'
import { dateOf, localDay, minutesText, parseMinutes, ROLE, useText } from './model.ts'
import type { PartProps } from './issue.tsx'
import { useSure } from './sure.tsx'

const EMPTY = { time: '', date: '', note: '', issue: '' }

export type TimeEntry = { minutes: number; workedOn: string | null; note: string }

type TimeDialogProps = { open: boolean; choosing?: string; day?: string; error: string; onClose: () => void; onLog: (entry: TimeEntry, issue: string) => Promise<boolean> }

export function TimeDialog({ open, choosing, day, error, onClose, onLog }: TimeDialogProps) {
  const t = useText()
  const fresh = { ...EMPTY, date: day ?? localDay(), issue: choosing ?? '' }
  const [draft, setDraft] = useState(fresh)
  const minutes = parseMinutes(draft.time)
  const set = (changes: Partial<typeof EMPTY>) => setDraft({ ...draft, ...changes })
  const submit = async () => {
    if (!minutes) return
    if (!(await onLog({ minutes, workedOn: draft.date || null, note: draft.note }, draft.issue))) return
    setDraft(fresh)
    onClose()
  }
  const issue = choosing === undefined ? null : <IssueSearch label={t('prj.time.issue')} value={choosing} without="" isFirst onChange={(chosen) => set({ issue: chosen })} />
  return (
    <Dialog title={t('prj.worklog.add')} open={open} onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        {choosing === '' ? issue : null}
        <TextField label={t('prj.worklog.time')} required value={draft.time} onChange={(time) => set({ time })} />
        {choosing === '' ? null : issue}
        <DateField label={t('prj.worklog.date')} value={draft.date} onChange={(date) => set({ date })} />
        <TextField label={t('prj.worklog.note')} value={draft.note} onChange={(note) => set({ note })} />
        <Buttons label={t('prj.worklog.add')} disabled={!minutes || (choosing !== undefined && draft.issue === '')} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

export function Worklog({ data, back, adding, onAdding }: PartProps) {
  const t = useText()
  const { act, error } = useAct()
  const { ask, question } = useSure()
  const { detail, project } = data
  const log = (entry: TimeEntry) => act('post', post(`/issues/${detail.issue.id}/worklogs`), { entry, back })
  if (detail.worklogs.length === 0 && !adding) return null
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.worklog.title')}</Text>
        {detail.timeSpent > 0 ? <Text tone="muted">{t('prj.worklog.logged', { time: minutesText(detail.timeSpent) })}</Text> : null}
        {detail.mayEdit ? <Button variant="text" onPress={() => onAdding(true)}>{t('prj.worklog.add')}</Button> : null}
      </Row>
      <List label={t('prj.worklog.title')}>
        {detail.worklogs.map((entry) => (
          <ListItem
            key={entry.id}
            title={entry.note === '' ? minutesText(entry.minutes) : entry.note.slice(0, 500)}
            meta={`${entry.userName ?? t('prj.deletedUser')} · ${dateOf(entry.workedOn, t)}`}
            leading={entry.note === '' ? undefined : [{ kind: 'text', text: minutesText(entry.minutes) }]}
            actions={project.role >= ROLE.member ? [{ id: 'delete', icon: 'trash', label: `${t('prj.worklog.delete')}: ${entry.workedOn}` }] : undefined}
            onAction={() => ask({ title: `${t('prj.worklog.delete')}: ${minutesText(entry.minutes)}`, run: () => void act('delete', remove(`/worklogs/${entry.id}`), { back }) })}
          />
        ))}
      </List>
      {question}
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <TimeDialog open={adding} error={error} onClose={() => onAdding(false)} onLog={log} />
    </Stack>
  )
}
