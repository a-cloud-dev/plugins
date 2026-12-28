import { Callout, Crumbs, Dialog, Icon, IconButton, Menu, NameField, Row, Spacer, Stack, StatusChip, Tag, Text, TitleField, Toast, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct, useTurn } from './act.ts'
import { get, patch, post, put, remove } from './generated.ts'
import { branchName } from './issue-code.tsx'
import { IssueActions, type Doing } from './issue-actions.tsx'
import { Steps } from './issue-steps.tsx'
import { useOffers } from './offers.ts'
import type { IssueProps } from './issue.tsx'
import { may, typeLook, useText } from './model.ts'

function Title({ data, back, full }: Pick<IssueProps, 'data' | 'back' | 'full'>) {
  const t = useText()
  const { act, error } = useAct()
  const [editing, setEditing] = useState(false)
  const { issue, mayEdit } = data.detail
  const [unsaved, setUnsaved] = useState<string | null>(null)
  const shown = unsaved ?? issue.summary
  const save = async (summary: string) => {
    setEditing(false)
    if (summary.trim() === '') return
    const isSaved = await act('patch', patch(`/issues/${issue.id}`), { patch: { summary }, back })
    setUnsaved(isSaved ? null : summary)
  }
  if (editing) return <NameField label={t('prj.field.summary')} initial={shown} onSave={(summary) => void save(summary)} onCancel={() => setEditing(false)} />
  if (!full) {
    return (
      <Row gap={1}>
        <Text size="large">{shown}</Text>
        {mayEdit ? <IconButton icon="edit" label={t('prj.issue.editSummary')} onPress={() => setEditing(true)} /> : null}
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      </Row>
    )
  }
  return (
    <Stack gap={1}>
      <TitleField label={t('prj.field.summary')} value={shown} readOnly={!mayEdit} onCommit={(summary) => void save(summary)} />
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
    </Stack>
  )
}

export function Head({ data, projects, back, closed, full }: IssueProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [asking, setAsking] = useState(false)
  const [doing, setDoing] = useState<Doing | null>(null)
  const [copied, setCopied] = useState({ count: 0, text: '' })
  const tell = (text: string) => setCopied({ count: copied.count + 1, text })
  const { detail, config, project } = data
  const type = config.types.find((entry) => entry.id === detail.issue.typeId)
  const level = type?.level ?? 1
  const secret = config.security.find((entry) => entry.id === detail.issue.securityId)
  const parent = detail.issue.parentKey
  const page = `/${project.key}/issues/${detail.issue.key}` as const
  const items = [
    { id: 'watch', label: t(detail.watching ? 'prj.issue.unwatch' : 'prj.issue.watch'), icon: 'eye', checked: detail.watching } as const,
    { id: 'vote', label: `${t(detail.voted ? 'prj.issue.unvote' : 'prj.issue.vote')} (${detail.votes})`, icon: 'star', checked: detail.voted } as const,
    { id: 'copy', label: t('prj.issue.copyLink'), icon: 'link', copy: get(page) } as const,
    ...(detail.codePlaces.length > 0 ? [{ id: 'branch', label: t('prj.code.branchName'), icon: 'copy', copy: branchName(detail.issue.key, detail.issue.summary) } as const] : []),
    ...(detail.mayEdit ? [
      { id: 'flag', label: t(detail.issue.flagged ? 'prj.issue.unflag' : 'prj.issue.flag'), icon: 'flag', checked: detail.issue.flagged } as const,
      { id: 'clone', label: t('prj.issue.clone'), icon: 'copy', separator: true } as const,
      ...(level === 2 ? [] : [{ id: 'relocate', label: t('prj.issue.relocate'), icon: 'folder' } as const]),
      ...(level === 0 ? [] : [{ id: 'convert', label: t(level === 2 ? 'prj.issue.toIssue' : 'prj.issue.toSubtask'), icon: 'subtask' } as const]),
    ] : []),
    ...(detail.mayEdit ? detail.rules.map(({ id, name }, at) => ({ id: `rule:${id}`, label: name, icon: 'bolt', separator: at === 0 }) as const) : []),
    ...(may(project, 'archive') && !project.archived ? [{ id: 'archive', label: t(detail.issue.archived ? 'prj.issue.restore' : 'prj.issue.archive'), icon: 'folder', separator: true } as const] : []),
    ...(may(project, 'remove') ? [{ id: 'delete', label: t('prj.delete'), icon: 'trash', danger: true } as const] : []),
  ]
  const runRule = async (id: number) => {
    const name = detail.rules.find((rule) => rule.id === id)?.name ?? ''
    if (await act('post', post(`/issues/${detail.issue.id}/rules/${id}`), { back })) tell(t('prj.rule.picked', { name }))
  }
  const choose = (id: string) => {
    if (id === 'watch') void act('put', put(`/issues/${detail.issue.id}/watch`), { watching: !detail.watching, back })
    if (id === 'vote') void act('put', put(`/issues/${detail.issue.id}/vote`), { voted: !detail.voted, back })
    if (id === 'clone' || id === 'relocate' || id === 'convert') setDoing(id)
    if (id === 'flag') void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { flagged: !detail.issue.flagged }, back })
    if (id === 'archive') void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { archived: !detail.issue.archived }, back })
    if (id.startsWith('rule:')) void runRule(Number(id.slice('rule:'.length)))
    if (id === 'copy') tell(t('prj.issue.linkCopied'))
    if (id === 'branch') tell(t('prj.code.branchCopied'))
    if (id === 'delete') setAsking(true)
  }
  useOffers('head', items.filter(({ id }) => id !== 'copy' && id !== 'branch').map(({ id, label }) => ({ id, label: `${detail.issue.key}: ${label}`, run: () => choose(id) })))
  const menu = <Menu label={t('prj.actions')} icon="more" items={items} onChoose={choose} />
  return (
    <Stack gap={2}>
      {full ? (
        <Row gap={2}>
          <Crumbs label={t('prj.issue.path')} items={[...(parent ? [{ label: (detail.issue.parentSummary ?? parent).slice(0, 200), to: get(`/${project.key}/issues/${parent}`) }] : []), { label: detail.issue.key }]} />
          <Spacer />
          <Steps issue={detail.issue.key} />
          {menu}
        </Row>
      ) : null}
      <Row gap={2}>
        <Icon {...typeLook(type)} label={type?.name ?? ''} />
        <Title data={data} back={back} full={full} />
        {full ? null : <Spacer />}
        {full ? null : menu}
      </Row>
      {detail.issue.flagged || secret ? (
        <Row gap={2}>
          {detail.issue.flagged ? <StatusChip label={t('prj.issue.flagged')} signal="red" /> : null}
          {secret ? <Tag label={secret.name} icon="lock" /> : null}
        </Row>
      ) : null}
      {detail.issue.archived ? <Callout>{t('prj.issue.isArchived')}</Callout> : null}
      {copied.count > 0 ? <Toast key={copied.count} message={copied.text} /> : null}
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <IssueActions key={doing ?? 'none'} doing={doing} data={data} projects={projects} back={back} onClose={() => setDoing(null)} />
      <Dialog title={`${t('prj.delete')}: ${detail.issue.key}`} open={asking} onClose={() => setAsking(false)}>
        <Buttons label={t('prj.delete')} danger onYes={() => { setAsking(false); void visit('delete', remove(`/issues/${detail.issue.id}`), { back: closed }) }} onClose={() => setAsking(false)} />
      </Dialog>
    </Stack>
  )
}
