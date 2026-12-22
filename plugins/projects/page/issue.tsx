import { Button, Dialog, Form, Icon, IconButton, Row, Stack, Tabs, Text, TextField, useState, useVisit } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { docLines, docText, isPlain, textToDoc } from './doc.ts'
import { get, patch, put, remove } from './generated.ts'
import { Activity, Comments } from './issue-comments.tsx'
import { Extras } from './issue-extras.tsx'
import { Fields } from './issue-fields.tsx'
import { Worklog } from './issue-worklog.tsx'
import type { Child } from './create-issue.tsx'
import { ROLE, typeLook, useText } from './model.ts'
import type { PanelData } from './types.ts'

export type IssueProps = { data: PanelData; back: string; closed: string; onSubtask: (child: Child) => void; full?: boolean }

function Head({ data, back, closed, full }: IssueProps) {
  const t = useText()
  const visit = useVisit()
  const { act, error } = useAct()
  const [asking, setAsking] = useState(false)
  const { detail, config, project } = data
  const type = config.types.find((entry) => entry.id === detail.issue.typeId)
  const parent = detail.issue.parentKey
  const page = `/${project.key}/issues/${detail.issue.key}` as const
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Row gap={2}>
          <Icon {...typeLook(type)} label={type?.name ?? ''} />
          <Text tone="muted">{detail.issue.key}</Text>
          {parent ? <Text tone="muted">{`/ ${parent}`}</Text> : null}
        </Row>
        <Row gap={1}>
          <IconButton icon="eye" label={t(detail.watching ? 'prj.issue.unwatch' : 'prj.issue.watch')} pressed={detail.watching} onPress={() => void act('put', put(`/issues/${detail.issue.id}/watch`), { watching: !detail.watching, back })} />
          {full ? null : <IconButton icon="open" label={t('prj.issue.openFull')} to={get(page)} />}
          {project.role >= ROLE.admin ? <IconButton icon="trash" label={t('prj.delete')} onPress={() => setAsking(true)} /> : null}
        </Row>
      </Row>
      {error ? <Text tone="danger">{error}</Text> : null}
      <Dialog title={`${t('prj.delete')}: ${detail.issue.key}`} open={asking} onClose={() => setAsking(false)}>
        <Button variant="danger" onPress={() => { setAsking(false); void visit('delete', remove(`/issues/${detail.issue.id}`), { back: closed }) }}>{t('prj.delete')}</Button>
      </Dialog>
    </Stack>
  )
}

function Title({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const current = data.detail.issue.summary
  const [summary, setSummary] = useState(current)
  if (!data.detail.mayEdit) return <Text size="large">{current}</Text>
  const changed = summary.trim() !== '' && summary !== current
  return (
    <Form error={error} onSubmit={() => void act('patch', patch(`/issues/${data.detail.issue.id}`), { patch: { summary }, back })}>
      <TextField label={t('prj.field.summary')} maxLength={255} value={summary} onChange={setSummary} />
      {changed ? <Button type="submit" variant="filled">{t('prj.save')}</Button> : null}
    </Form>
  )
}

function Description({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail } = data
  const current = docText(detail.description)
  const [text, setText] = useState(current)
  const editable = detail.mayEdit && isPlain(detail.description)
  const save = () => void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { description: textToDoc(text) }, back })
  if (!editable) {
    return (
      <Stack gap={1}>
        <Text tone="muted">{t('prj.description')}</Text>
        {docLines(detail.description).map((line, index) => <Text key={index}>{line}</Text>)}
      </Stack>
    )
  }
  return (
    <Form error={error} onSubmit={save}>
      <TextField label={t('prj.description')} multiline value={text} onChange={setText} />
      {text !== current ? <Button type="submit" variant="filled">{t('prj.save')}</Button> : null}
    </Form>
  )
}

export function Issue(props: IssueProps) {
  const t = useText()
  const [tab, setTab] = useState('comments')
  const { detail } = props.data
  const body = (
    <Stack gap={4}>
      <Title {...props} />
      {props.full ? null : <Fields {...props} />}
      <Description {...props} />
      <Extras {...props} />
      <Worklog {...props} />
      <Tabs
        label={t('prj.activity')}
        active={tab}
        onChange={setTab}
        items={[{ id: 'comments', label: `${t('prj.comments')} (${detail.comments.length})` }, { id: 'activity', label: t('prj.activity') }]}
      />
      {tab === 'comments' ? <Comments {...props} /> : <Activity {...props} />}
    </Stack>
  )
  return (
    <Stack gap={3}>
      <Head {...props} />
      {props.full ? (
        <Stack gap={6} aside>
          {body}
          <Fields {...props} />
        </Stack>
      ) : (
        body
      )}
    </Stack>
  )
}
