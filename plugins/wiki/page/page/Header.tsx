import { AppHeader, Button, Hotkey, Icon, IconButton, Menu, Row, Spacer, Tag, Text, useT, useVisit } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill, named } from '../shared/format.ts'
import { COVERS } from '../shared/look.ts'
import { reaches, type Crumb, type FrameData, type PageInfo } from '../shared/types.ts'

export type Tool = 'move' | 'copy' | 'restrict' | 'template' | 'look' | 'attach' | null
type Props = { page: PageInfo; frame: FrameData; act: Act; wide: boolean; onWide: () => void; onTool: (tool: Tool) => void }

export function Crumbs({ crumbs }: { crumbs: Crumb[] }) {
  return (
    <Row gap={1} wrap>
      {crumbs.map((crumb) => (
        <Tag key={crumb.path} label={crumb.label.slice(0, 100)} to={crumb.path} />
      ))}
    </Row>
  )
}

function entries(page: PageInfo, archived: boolean, wide: boolean, t: (key: string) => string) {
  const canEdit = reaches(page.role, 'edit') && page.state === 'current' && !archived
  const all = [
    { id: 'link', label: t('page.link'), icon: 'link' as const, copy: `/pages/${page.id}` },
    { id: 'history', label: t('page.history'), icon: 'clock' as const },
    { id: 'export', label: t('page.export'), icon: 'download' as const },
    { id: 'wide', label: t('page.wide'), checked: wide },
    canEdit && { id: 'attach', label: t('attach.add'), icon: 'paperclip' as const, separator: true },
    canEdit && { id: 'look', label: t('page.look'), icon: 'star' as const },
    canEdit && { id: 'restrict', label: t('page.restrict'), icon: 'lock' as const },
    { id: 'copy', label: t('page.copy'), icon: 'copy' as const, separator: !canEdit },
    canEdit && { id: 'move', label: t('page.move'), icon: 'open' as const },
    canEdit && { id: 'template', label: t('template.save'), icon: 'note' as const },
    canEdit && !page.home && { id: 'home', label: t('page.home'), icon: 'app' as const },
    canEdit && !page.home && { id: 'archive', label: t('page.archive'), icon: 'package' as const, separator: true },
    canEdit && !page.home && { id: 'trash', label: t('page.trash'), icon: 'trash' as const, danger: true },
  ]
  return all.filter((entry) => entry !== false)
}

export function Header({ page, frame, act, wide, onWide, onTool }: Props) {
  const t = useT()
  const visit = useVisit()
  const path = `/pages/${page.id}`
  const archived = frame.space?.archived ?? false
  const canEdit = reaches(page.role, 'edit') && page.state === 'current' && !archived
  const edit = () => void visit('get', `${path}/edit`)
  const choose = (id: string) => {
    if (id === 'history' || id === 'export') void visit('get', `${path}/${id}`)
    else if (id === 'wide') onWide()
    else if (id === 'home') void act.run('put', `${path}/home`, {}, t('page.home.done'))
    else if (id === 'trash') void act.run('put', `${path}/state`, { state: 'trashed' }, t('page.trashed'))
    else if (id === 'archive') void act.run('put', `${path}/state`, { state: 'archived' }, t('page.archived'))
    else if (id === 'move' || id === 'copy' || id === 'restrict' || id === 'template' || id === 'look' || id === 'attach') onTool(id)
  }
  return (
    <AppHeader title={named(page.emoji, page.title || t('untitled'))} colour={COVERS[page.cover]}>
      {page.restricted ? <Icon icon="lock" label={t('page.restricted')} signal="amber" /> : null}
      {canEdit ? <Button onPress={edit}>{t('page.edit')}</Button> : null}
      <Menu label={t('page.more')} icon="more" items={entries(page, archived, wide, t)} onChoose={choose} />
      {canEdit ? <Hotkey keys="e" label={t('page.edit')} onPress={edit} /> : null}
    </AppHeader>
  )
}

type BarProps = { page: PageInfo; crumbs: Crumb[]; comments: number; act: Act; onComments: () => void }

export function Bar({ page, crumbs, comments, act, onComments }: BarProps) {
  const t = useT()
  const mark = (name: 'star' | 'watch') => {
    const on = name === 'star' ? !page.starred : !page.watching
    void act.run('put', `/pages/${page.id}/marks/${name}`, { on }, t(`page.${name}.${on ? 'on' : 'off'}`))
  }
  return (
    <Row gap={2} wrap>
      <Crumbs crumbs={crumbs} />
      <Spacer />
      <IconButton icon="star" label={t(page.starred ? 'page.unstar' : 'page.star')} pressed={page.starred} onPress={() => mark('star')} />
      <IconButton icon="bell" label={t(page.watching ? 'page.unwatch' : 'page.watch')} pressed={page.watching} onPress={() => mark('watch')} />
      <Button variant="text" onPress={onComments}>
        {fill(t('comments.count'), { n: comments })}
      </Button>
      <Hotkey keys="f" label={t('page.star')} onPress={() => mark('star')} />
      <Hotkey keys="w" label={t('page.watch')} onPress={() => mark('watch')} />
      <Hotkey keys="m" label={t('comments')} onPress={onComments} />
    </Row>
  )
}

export function Gone({ page, act }: { page: PageInfo; act: Act }) {
  const t = useT()
  if (page.state === 'current') return null
  const restore = () => void act.run('put', `/pages/${page.id}/state`, { state: 'current' }, t('trash.restored'))
  return (
    <Row gap={3}>
      <Icon icon={page.state === 'trashed' ? 'trash' : 'package'} label={t(`page.${page.state}`)} signal="amber" />
      <Text>{t(`page.is.${page.state}`)}</Text>
      {reaches(page.role, 'edit') ? <Button onPress={restore}>{t('trash.restore')}</Button> : null}
    </Row>
  )
}
