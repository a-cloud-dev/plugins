import { Callout, Dialog, Icon, Menu, Row, Stack, StatusChip, Tag, Text, Toast, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct, useTurn } from './act.ts'
import { get, patch, put, remove } from './generated.ts'
import { IssueActions, type Doing } from './issue-actions.tsx'
import { StatusChoice } from './issue-fields.tsx'
import type { IssueProps } from './issue.tsx'
import { labelSignal, may, typeLook, useText } from './model.ts'

export function Head({ data, projects, back, closed, full }: IssueProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [asking, setAsking] = useState(false)
  const [doing, setDoing] = useState<Doing | null>(null)
  const [copied, setCopied] = useState(0)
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
    ...(full ? [] : [{ id: 'open', label: t('prj.issue.openFull'), icon: 'open' } as const]),
    ...(detail.mayEdit ? [
      { id: 'flag', label: t(detail.issue.flagged ? 'prj.issue.unflag' : 'prj.issue.flag'), icon: 'flag', checked: detail.issue.flagged } as const,
      { id: 'clone', label: t('prj.issue.clone'), icon: 'copy', separator: true } as const,
      ...(level === 2 ? [] : [{ id: 'relocate', label: t('prj.issue.relocate'), icon: 'folder' } as const]),
      ...(level === 0 ? [] : [{ id: 'convert', label: t(level === 2 ? 'prj.issue.toIssue' : 'prj.issue.toSubtask'), icon: 'subtask' } as const]),
    ] : []),
    ...(may(project, 'archive') && !project.archived ? [{ id: 'archive', label: t(detail.issue.archived ? 'prj.issue.restore' : 'prj.issue.archive'), icon: 'folder', separator: true } as const] : []),
    ...(may(project, 'remove') ? [{ id: 'delete', label: t('prj.delete'), icon: 'trash', danger: true } as const] : []),
  ]
  const choose = (id: string) => {
    if (id === 'watch') void act('put', put(`/issues/${detail.issue.id}/watch`), { watching: !detail.watching, back })
    if (id === 'vote') void act('put', put(`/issues/${detail.issue.id}/vote`), { voted: !detail.voted, back })
    if (id === 'clone' || id === 'relocate' || id === 'convert') setDoing(id)
    if (id === 'flag') void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { flagged: !detail.issue.flagged }, back })
    if (id === 'archive') void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { archived: !detail.issue.archived }, back })
    if (id === 'copy') setCopied(copied + 1)
    if (id === 'open') void visit('get', get(page))
    if (id === 'delete') setAsking(true)
  }
  return (
    <Stack gap={2}>
      <Row gap={2} align="between" wrap>
        <Row gap={2}>
          {parent ? <Tag label={(detail.issue.parentSummary ?? parent).slice(0, 60)} signal={labelSignal(parent)} to={get(`/${project.key}/issues/${parent}`)} /> : null}
          <Icon {...typeLook(type)} label={type?.name ?? ''} />
          <Text tone="muted">{detail.issue.key}</Text>
          {detail.issue.flagged ? <StatusChip label={t('prj.issue.flagged')} signal="red" /> : null}
          {secret ? <Tag label={secret.name} icon="lock" /> : null}
        </Row>
        <Row gap={2}>
          <StatusChoice data={data} back={back} />
          <Menu label={t('prj.more')} icon="more" items={items} onChoose={choose} />
        </Row>
      </Row>
      {detail.issue.archived ? <Callout>{t('prj.issue.isArchived')}</Callout> : null}
      {copied > 0 ? <Toast key={copied} message={t('prj.issue.linkCopied')} /> : null}
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <IssueActions key={doing ?? 'none'} doing={doing} data={data} projects={projects} back={back} onClose={() => setDoing(null)} />
      <Dialog title={`${t('prj.delete')}: ${detail.issue.key}`} open={asking} onClose={() => setAsking(false)}>
        <Buttons label={t('prj.delete')} danger onYes={() => { setAsking(false); void visit('delete', remove(`/issues/${detail.issue.id}`), { back: closed }) }} onClose={() => setAsking(false)} />
      </Dialog>
    </Stack>
  )
}
