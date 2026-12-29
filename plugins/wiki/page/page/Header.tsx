import { AppHeader, Button, Callout, Hotkey, IconButton, Menu, Spacer, useFormat, useT, useVisit } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { attach } from './Files.tsx'
import { Path } from '../shared/Path.tsx'
import { reaches, type FrameData, type PageInfo } from '../shared/types.ts'

export type Tool = 'move' | 'copy' | 'restrict' | 'template' | 'excerpt' | 'look' | 'status' | 'day' | 'share' | 'owner' | 'watchers' | 'more' | null
type Props = { page: PageInfo; frame: FrameData; act: Act; panel: boolean; comments: number; onTool: (tool: Tool) => void; onComments: () => void; onWrite: () => void }

function entries(t: (key: string) => string, page: PageInfo, frame: FrameData, canEdit: boolean) {
  const mayLeave = canEdit && frame.space?.home !== page.id
  return [
    { id: 'link', label: t('page.link'), icon: 'link' as const, copy: `/pages/${page.id}` },
    { id: 'history', label: t('page.history'), icon: 'clock' as const },
    { id: 'watch', label: t('page.watch'), icon: 'bell' as const, checked: page.watching },
    canEdit && { id: 'restrict', label: t('page.restrict'), icon: 'lock' as const },
    canEdit && { id: 'attach', label: t('attach.add'), icon: 'paperclip' as const, file: { multiple: true } },
    canEdit && { id: 'move', label: t('page.move'), icon: 'open' as const, separator: true },
    { id: 'copy', label: t('page.copy'), icon: 'copy' as const },
    { id: 'export', label: t('page.export'), icon: 'download' as const },
    { id: 'more', label: t('page.rest'), icon: 'settings' as const },
    mayLeave && { id: 'archive', label: t('page.archive'), icon: 'package' as const, separator: true },
    mayLeave && { id: 'trash', label: t('page.trash'), icon: 'trash' as const, danger: true },
  ].filter((entry) => entry !== false)
}

export function Header({ page, frame, act, panel, comments, onTool, onComments, onWrite }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const visit = useVisit()
  const path = `/pages/${page.id}`
  const archived = frame.space?.archived ?? false
  const canEdit = reaches(page.role, 'edit') && page.state === 'current' && !archived
  const edit = () => void visit('get', `${path}/edit`)
  const mark = (name: 'star' | 'watch') => {
    const on = name === 'star' ? !page.starred : !page.watching
    void act.run('put', `${path}/marks/${name}`, { on }, { done: name === 'watch' ? t(`page.watch.${on ? 'on' : 'off'}`) : '' })
  }
  const choose = (id: string) => {
    if (id === 'history' || id === 'export') void visit('get', `${path}/${id}`)
    else if (id === 'watch') mark('watch')
    else if (id === 'trash') void act.run('put', `${path}/state`, { state: 'trashed' })
    else if (id === 'archive') void act.run('put', `${path}/state`, { state: 'archived' })
    else if (id === 'move' || id === 'copy' || id === 'restrict' || id === 'more') onTool(id)
  }
  return (
    <AppHeader title={page.title || t('untitled')}>
      <Path frame={frame} />
      <Spacer />
      {panel ? null : (
        <IconButton icon="comment" label={comments === 0 ? t('comments') : fill('comments.count', { n: comments })} count={comments} onPress={onComments} />
      )}
      <IconButton icon="star" label={t(page.starred ? 'page.unstar' : 'page.star')} pressed={page.starred} onPress={() => mark('star')} />
      {page.published && page.state === 'current' ? <IconButton icon="share" label={t('share.title')} onPress={() => onTool('share')} /> : null}
      {canEdit ? <Button onPress={edit}>{t('page.edit')}</Button> : null}
      <Menu label={t('page.more')} icon="more" items={entries(t, page, frame, canEdit)} onChoose={choose} onFile={({ files }) => attach(act, page.id, files, t('attach.done'))} />
      {canEdit ? <Hotkey keys="e" label={t('page.edit')} onPress={edit} /> : null}
      <Hotkey keys="f" label={t('page.star')} onPress={() => mark('star')} />
      <Hotkey keys="w" label={t('page.watch')} onPress={() => mark('watch')} />
      <Hotkey keys="m" label={t('comments')} onPress={onWrite} />
    </AppHeader>
  )
}

export function Gone({ page, act }: { page: PageInfo; act: Act }) {
  const t = useT()
  if (page.state === 'current') return null
  const restore = () => void act.run('put', `/pages/${page.id}/state`, { state: 'current' })
  return (
    <Callout tone="warning" title={t(`page.is.${page.state}`)}>
      {reaches(page.role, 'edit') ? <Button onPress={restore}>{t('trash.restore')}</Button> : null}
    </Callout>
  )
}
