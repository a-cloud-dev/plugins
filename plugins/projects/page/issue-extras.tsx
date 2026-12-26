import { Button, Callout, CommandPicker, Dialog, Form, IconButton, List, ProgressBar, Row, Select, Stack, Text, useCall, useEffect, useForm, useState, type Mark } from '@a-cloud/ui'
import { useAct, useRefusal, useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import { ListItem } from './fitting.tsx'
import { get, post, remove } from './generated.ts'
import { assigneeMark, LINK_KINDS, statusSignal, typeMark, useText } from './model.ts'
import type { IssueProps, PartProps } from './issue.tsx'
import { IssueSearch } from './issue-search.tsx'
import type { IssueRow } from './types.ts'
import { WebLinkForm, WebLinkRows } from './web-links.tsx'

const WEB = 'web'

export function Subtasks({ data, back, onSubtask }: IssueProps) {
  const t = useText()
  const call = useCall()
  const visit = useTurn()
  const refusal = useRefusal()
  const [error, setError] = useState('')
  const { detail, config, project } = data
  const done = detail.subtasks.filter((issue) => issue.resolved).length
  const total = detail.subtasks.length
  const level = config.types.find((type) => type.id === detail.issue.typeId)?.level ?? 1
  const title = t(level === 0 ? 'prj.children' : 'prj.subtasks')
  const adding = t(level === 0 ? 'prj.children.add' : 'prj.subtask.add')
  const canAdd = detail.mayEdit && config.types.some((type) => type.level === level + 1)
  const kind = config.types.find((type) => type.level === level + 1)
  const quick = async (summary: string) => {
    const { errors } = await call('post', post(`/${project.key}/issues`), { issue: { typeId: kind?.id, summary, parentId: detail.issue.id } })
    const refused = refusal(errors)
    setError(refused === undefined ? '' : t('prj.refused.created', { error: refused, summary }))
    void visit('get', back as `/${string}`)
  }
  const ends = (issue: IssueRow): Mark[] => {
    const status = config.statuses.find((entry) => entry.id === issue.statusId)
    return [...(status ? [{ kind: 'chip', tinted: true, label: status.name, signal: statusSignal(status, config.statuses) } as const] : []), assigneeMark(issue, t('prj.unassigned'))]
  }
  const { act, error: refused } = useAct()
  const [moving, setMoving] = useState<IssueRow | null>(null)
  const move = (status: string) => {
    if (moving) void act('post', post(`/issues/${moving.id}/move`), { to: { statusId: Number(status) }, back })
    setMoving(null)
  }
  if (total === 0) return null
  return (
    <Stack gap={2}>
      <CommandPicker label={t('prj.issue.changeStatus')} open={moving !== null} placeholder={moving?.key ?? ''} options={config.statuses.map((status) => ({ id: String(status.id), label: status.name }))} onChoose={move} onClose={() => setMoving(null)} />
      <Row gap={2} align="between">
        <Text>{title}</Text>
        {canAdd ? <IconButton icon="plus" label={adding} onPress={() => onSubtask({ parent: detail.issue.id, childLevel: level + 1 })} /> : null}
      </Row>
      {error || refused ? <Callout tone="danger">{error || refused}</Callout> : null}
      {total > 0 ? <ProgressBar value={done / total} label={t('prj.release.progress', { done, total })} /> : null}
      <List label={title} {...(canAdd ? { add: adding, onAdd: (summary: string) => void quick(summary) } : {})}>
        {detail.subtasks.map((issue) => (
          <ListItem
            key={issue.id}
            title={issue.summary.slice(0, 500)}
            struck={issue.resolved}
            trailing={ends(issue)}
            {...(detail.mayEdit ? { actions: [{ id: 'status', icon: 'edit' as const, label: `${t('prj.issue.changeStatus')}: ${issue.key}` }], onAction: () => setMoving(issue) } : {})}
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
  const [isWeb, setWeb] = useState(false)
  const kinds = [...LINK_KINDS.map((kind) => ({ value: kind, label: t(`prj.link.${kind}`) })), { value: WEB, label: t('prj.link.web') }]
  const choose = (kind: string) => {
    setWeb(kind === WEB)
    if (kind !== WEB) form.setData({ kind })
  }
  if (detail.links.length + detail.webLinks.length === 0 && !adding) return null
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text>{t('prj.links')}</Text>
        {detail.mayEdit ? <IconButton icon="plus" label={t('prj.link.add')} onPress={() => onAdding(true)} /> : null}
      </Row>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      {detail.links.length === 0 ? null : <List label={t('prj.links')}>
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
      </List>}
      {detail.webLinks.length === 0 ? null : <WebLinkRows label={t('prj.web.links')} links={detail.webLinks} mayEdit={detail.mayEdit} back={back} />}
      <Dialog title={t('prj.link.add')} open={adding} onClose={() => onAdding(false)}>
        <Stack gap={3}>
        <Select label={t('prj.link.kind')} value={isWeb ? WEB : form.data.kind} options={kinds} onChange={choose} />
        {isWeb ? <WebLinkForm place={{ issue: detail.issue.id }} back={back} onDone={() => onAdding(false)} /> : <Form error={form.error} onSubmit={submit}>
          <IssueSearch label={t('prj.link.issue')} value={form.data.issue} error={form.errors.issue} without={detail.issue.key} onChange={(issue) => form.setData({ issue })} />
          <Button type="submit" variant="filled" disabled={form.processing || form.data.issue === ''}>{t('prj.add')}</Button>
        </Form>}
        </Stack>
      </Dialog>
    </Stack>
  )
}
