import { Button, Dialog, Icon, Menu, Row, Stack, Tabs, Text, TextField, Toast, useState, useVisit } from '@a-cloud/ui'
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
  const [copied, setCopied] = useState(0)
  const { detail, config, project } = data
  const type = config.types.find((entry) => entry.id === detail.issue.typeId)
  const parent = detail.issue.parentKey
  const page = `/${project.key}/issues/${detail.issue.key}` as const
  const items = [
    { id: 'watch', label: t(detail.watching ? 'prj.issue.unwatch' : 'prj.issue.watch'), icon: 'eye', checked: detail.watching } as const,
    { id: 'copy', label: t('prj.issue.copyLink'), icon: 'link', copy: get(page) } as const,
    ...(full ? [] : [{ id: 'open', label: t('prj.issue.openFull'), icon: 'open' } as const]),
    ...(project.role >= ROLE.admin ? [{ id: 'delete', label: t('prj.delete'), icon: 'trash', danger: true, separator: true } as const] : []),
  ]
  const choose = (id: string) => {
    if (id === 'watch') void act('put', put(`/issues/${detail.issue.id}/watch`), { watching: !detail.watching, back })
    if (id === 'copy') setCopied(copied + 1)
    if (id === 'open') void visit('get', get(page))
    if (id === 'delete') setAsking(true)
  }
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Row gap={2}>
          <Icon {...typeLook(type)} label={type?.name ?? ''} />
          <Text tone="muted">{detail.issue.key}</Text>
          {parent ? <Text tone="muted">{`/ ${parent}`}</Text> : null}
        </Row>
        <Menu label={t('prj.more')} icon="more" items={items} onChoose={choose} />
      </Row>
      {copied > 0 ? <Toast key={copied} message={t('prj.issue.linkCopied')} /> : null}
      {error ? <Text tone="danger">{error}</Text> : null}
      <Dialog title={`${t('prj.delete')}: ${detail.issue.key}`} open={asking} onClose={() => setAsking(false)}>
        <Row gap={2} align="end">
          <Button variant="text" onPress={() => setAsking(false)}>{t('prj.cancel')}</Button>
          <Button variant="danger" onPress={() => { setAsking(false); void visit('delete', remove(`/issues/${detail.issue.id}`), { back: closed }) }}>{t('prj.delete')}</Button>
        </Row>
      </Dialog>
    </Stack>
  )
}

function Title({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const current = data.detail.issue.summary
  if (!data.detail.mayEdit) return <Text size="large">{current}</Text>
  const save = (summary: string) => {
    if (summary.trim() !== '') void act('patch', patch(`/issues/${data.detail.issue.id}`), { patch: { summary }, back })
  }
  return <TextField label={t('prj.field.summary')} maxLength={255} value={current} error={error} onCommit={save} />
}

function Description({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail } = data
  if (!detail.mayEdit || !isPlain(detail.description)) {
    return (
      <Stack gap={1}>
        <Text tone="muted">{t('prj.description')}</Text>
        {docLines(detail.description).map((line, index) => <Text key={index}>{line}</Text>)}
      </Stack>
    )
  }
  const save = (text: string) => void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { description: textToDoc(text) }, back })
  return <TextField label={t('prj.description')} multiline value={docText(detail.description)} error={error} onCommit={save} />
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
