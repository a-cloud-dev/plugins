import { AppHeader, Button, Callout, Hotkey, IconButton, Menu, Spacer, useT, useVisit } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { Path } from '../shared/Path.tsx'
import { setShortcut } from '../shared/Shortcuts.tsx'
import { reaches, type FrameData, type PageInfo } from '../shared/types.ts'

export type Tool = 'move' | 'copy' | 'restrict' | 'template' | 'excerpt' | 'look' | 'attach' | 'status' | 'day' | 'share' | 'owner' | 'watchers' | null
type Props = { page: PageInfo; frame: FrameData; act: Act; wide: boolean; panel: boolean; comments: number; onWide: () => void; onTool: (tool: Tool) => void; onComments: () => void; onWrite: () => void }

function entries(page: PageInfo, archived: boolean, isHome: boolean, isPost: boolean, wide: boolean, isShortcut: boolean, t: (key: string) => string) {
  const canEdit = reaches(page.role, 'edit') && page.state === 'current' && !archived
  const all = [
    { id: 'link', label: t('page.link'), icon: 'link' as const, copy: `/pages/${page.id}` },
    !isPost && { id: 'below', label: t('search.below'), icon: 'search' as const },
    { id: 'history', label: t('page.history'), icon: 'clock' as const },
    { id: 'export', label: t('page.export'), icon: 'download' as const },
    { id: 'watch', label: t('page.watch'), icon: 'bell' as const, checked: page.watching },
    page.following !== null && { id: 'follow', label: fill(t('page.follow'), { name: page.owner.name }), icon: 'people' as const, checked: page.following },
    { id: 'wide', label: t('page.wide'), checked: wide },
    canEdit && { id: 'attach', label: t('attach.add'), icon: 'paperclip' as const, separator: true },
    canEdit && { id: 'look', label: t('page.look'), icon: 'star' as const },
    canEdit && page.posted_at !== null && { id: 'day', label: t('blog.day'), icon: 'calendar' as const },
    canEdit && { id: 'restrict', label: t('page.restrict'), icon: 'lock' as const },
    canEdit && page.published && { id: 'watchers', label: t('watchers.title'), icon: 'bell' as const },
    canEdit && page.published && !isPost && (page.me.id === page.owner.id || page.role === 'admin') && { id: 'owner', label: t('owner.title'), icon: 'people' as const },
    { id: 'copy', label: t('page.copy'), icon: 'copy' as const, separator: !canEdit },
    canEdit && { id: 'move', label: t('page.move'), icon: 'open' as const },
    canEdit && { id: 'template', label: t('template.save'), icon: 'note' as const },
    canEdit && page.published && { id: 'excerpt', label: t('page.excerpt'), icon: 'note' as const },
    canEdit && !isHome && !isPost && { id: 'home', label: t('page.home'), icon: 'app' as const },
    canEdit && page.published && page.role === 'admin' && { id: 'shortcut', label: t('shortcuts.page'), icon: 'bookmark' as const, checked: isShortcut },
    canEdit && !isHome && { id: 'archive', label: t('page.archive'), icon: 'package' as const, separator: true },
    canEdit && !isHome && { id: 'trash', label: t('page.trash'), icon: 'trash' as const, danger: true },
  ]
  return all.filter((entry) => entry !== false)
}

export function Header({ page, frame, act, wide, panel, comments, onWide, onTool, onComments, onWrite }: Props) {
  const t = useT()
  const visit = useVisit()
  const path = `/pages/${page.id}`
  const archived = frame.space?.archived ?? false
  const canEdit = reaches(page.role, 'edit') && page.state === 'current' && !archived
  const isShortcut = frame.shortcuts.some((one) => one.page === page.id)
  const edit = () => void visit('get', `${path}/edit`)
  const mark = (name: 'star' | 'watch') => {
    const on = name === 'star' ? !page.starred : !page.watching
    void act.run('put', `${path}/marks/${name}`, { on }, name === 'watch' ? t(`page.watch.${on ? 'on' : 'off'}`) : '')
  }
  const follow = () => {
    const on = page.following === false
    void act.run('put', `/following/${page.owner.id}`, { on }, fill(t(`follow.${on ? 'on' : 'off'}`), { name: page.owner.name }))
  }
  const choose = (id: string) => {
    if (id === 'below') void visit('get', `/search?under=${page.id}`)
    else if (id === 'history' || id === 'export') void visit('get', `${path}/${id}`)
    else if (id === 'watch') mark('watch')
    else if (id === 'follow') follow()
    else if (id === 'shortcut' && frame.space) setShortcut(act, frame.space, page.id, !isShortcut)
    else if (id === 'wide') onWide()
    else if (id === 'home') void act.run('put', `${path}/home`, {}, t('page.home.done'))
    else if (id === 'trash') void act.run('put', `${path}/state`, { state: 'trashed' })
    else if (id === 'archive') void act.run('put', `${path}/state`, { state: 'archived' })
    else if (id === 'move' || id === 'copy' || id === 'restrict' || id === 'template' || id === 'excerpt' || id === 'look' || id === 'attach' || id === 'day' || id === 'owner' || id === 'watchers') onTool(id)
  }
  return (
    <AppHeader title={page.title || t('untitled')}>
      <Path frame={frame} />
      <Spacer />
      {panel ? null : (
        <IconButton icon="comment" label={comments === 0 ? t('comments') : fill(t('comments.count'), { n: comments })} count={comments} onPress={onComments} />
      )}
      <IconButton icon="star" label={t(page.starred ? 'page.unstar' : 'page.star')} pressed={page.starred} onPress={() => mark('star')} />
      {page.published && page.state === 'current' ? <IconButton icon="share" label={t('share.title')} onPress={() => onTool('share')} /> : null}
      {canEdit ? <Button onPress={edit}>{t('page.edit')}</Button> : null}
      <Menu label={t('page.more')} icon="more" items={entries(page, archived, frame.space?.home === page.id, frame.post, wide, isShortcut, t)} onChoose={choose} />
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
