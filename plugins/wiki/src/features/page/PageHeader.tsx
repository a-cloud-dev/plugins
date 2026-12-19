import { useState } from 'react'
import { useT } from '@/i18n'
import { useConnect } from '@/features/connect/light'
import { Button, IconButton } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { Crumbs } from '@/ui/Crumbs'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { download } from '@/ui/hooks/download'
import { printPage } from '@/ui/hooks/saveText'
import type { WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'
import { navigate, send, visit } from '../data/api'
import { LookDialog } from '../dialogs/LookDialog'
import { MoveDialog } from '../dialogs/MoveDialog'
import { RestrictionsDialog } from '../dialogs/RestrictionsDialog'
import { TemplateDialog } from '../dialogs/TemplateDialog'
import { canComment, canEdit } from '../model/context'
import { ArchiveIcon, BellIcon, CopyIcon, EllipsisIcon, FileDownIcon, FileIcon, FolderInputIcon, HistoryIcon, HouseIcon, LockIcon, MessageSquareTextIcon, PencilIcon, PrinterIcon, StarIcon, Trash2Icon } from 'lucide-react'

type Props = { page: WikiPageView; space: WikiSpaceView; crumbs: readonly WikiNode[]; commentCount: number; panel: boolean; onPanel: () => void }

type Dialog = 'move' | 'copy' | 'restrict' | 'look' | 'template' | null

export function PageHeader({ page, space, crumbs, commentCount, panel, onPanel }: Props) {
  const t = useT()
  const [dialog, setDialog] = useState<Dialog>(null)
  const editor = canEdit(page.role) && !space.archived
  const star = () => send('put', `/wiki/pages/${page.id}/star`, { on: !page.starred, emoji: null })
  const watch = () => send('put', `/wiki/pages/${page.id}/watch`, { on: !page.watching, emoji: null })
  const state = (value: string) => navigate('put', `/wiki/pages/${page.id}/state`, { state: value })
  const phone = useIsPhone()
  const connect = useConnect()
  const suite = connect.topic({ title: page.title || t('wiki.untitled'), link: `/wiki/pages/${page.id}` }, 'wiki')
  const entries: MenuEntry[] = [
    ...(phone
      ? [
          { id: 'star', label: page.starred ? t('wiki.page.unstar') : t('wiki.page.star'), icon: StarIcon, onSelect: star },
          { id: 'watch', label: page.watching ? t('wiki.page.unwatch') : t('wiki.page.watch'), icon: BellIcon, onSelect: watch },
        ]
      : []),
    { id: 'history', label: t('wiki.page.history'), icon: HistoryIcon, onSelect: () => visit(`/wiki/pages/${page.id}/history`) },
    { id: 'pdf', label: t('wiki.export.pdf'), icon: FileDownIcon, onSelect: () => download(`/wiki/pages/${page.id}/export.pdf`) },
    { id: 'docx', label: t('wiki.export.docx'), icon: FileDownIcon, onSelect: () => download(`/wiki/pages/${page.id}/export.docx`) },
    { id: 'print', label: t('wiki.page.print'), icon: PrinterIcon, onSelect: printPage },
    ...(suite.length > 0 ? [{ kind: 'separator' as const, id: 'sep-connect' }, ...suite] : []),
    ...(editor
      ? ([
          { kind: 'separator', id: 's1' },
          { id: 'look', label: t('wiki.page.look'), icon: PencilIcon, onSelect: () => setDialog('look') },
          { id: 'copy', label: t('wiki.page.copy'), icon: CopyIcon, onSelect: () => setDialog('copy') },
          { id: 'move', label: t('wiki.page.move'), icon: FolderInputIcon, onSelect: () => setDialog('move') },
          { id: 'restrict', label: t('wiki.page.restrict'), icon: LockIcon, onSelect: () => setDialog('restrict') },
          { id: 'template', label: t('wiki.page.template'), icon: FileIcon, onSelect: () => setDialog('template') },
          ...(space.role === 'admin' ? [{ id: 'home', label: t('wiki.page.home'), icon: HouseIcon, onSelect: () => send('put', `/wiki/spaces/${space.id}/home`, { pageId: page.id }) }] : []),
          { kind: 'separator', id: 's2' },
          { id: 'archive', label: t('wiki.page.archive'), icon: ArchiveIcon, onSelect: () => state('archived') },
          { id: 'trash', label: t('wiki.page.trash'), icon: Trash2Icon, danger: true, onSelect: () => state('trashed') },
        ] satisfies MenuEntry[])
      : []),
  ]
  const full = [
    { id: 'space', label: `${space.emoji} ${space.name}`.trim(), href: space.homePageId ? `/wiki/pages/${space.homePageId}` : '/wiki/spaces' },
    ...crumbs.map((node) => ({ id: String(node.id), label: node.title || t('wiki.untitled'), href: `/wiki/pages/${node.id}` })),
    { id: 'page', label: page.title || t('wiki.untitled') },
  ]
  const trail = phone ? full.slice(-2) : full
  return (
    <header className="sticky top-0 z-10 flex min-h-toolbar items-center gap-1 border-b border-border bg-background px-4 py-1 md:px-6 print:hidden">
      <Crumbs items={trail} label={t('wiki.breadcrumb')} />
      {phone ? null : <IconButton icon={StarIcon} filled={page.starred} label={page.starred ? t('wiki.page.unstar') : t('wiki.page.star')} onClick={star} />}
      {phone ? null : <IconButton icon={BellIcon} filled={page.watching} label={page.watching ? t('wiki.page.unwatch') : t('wiki.page.watch')} onClick={watch} />}
      {canComment(page.role) || commentCount > 0 ? (
        <Button variant={panel ? 'tonal' : 'text'} compact icon={MessageSquareTextIcon} onClick={onPanel}>
          {commentCount > 0 ? t('wiki.comments.count', { n: commentCount }) : t('wiki.comments')}
        </Button>
      ) : null}
      {editor ? (
        <Button variant="filled" icon={PencilIcon} href={`/wiki/pages/${page.id}/edit`}>
          {t('wiki.page.edit')}
        </Button>
      ) : null}
      <Menu align="end" trigger={<IconButton icon={EllipsisIcon} label={t('wiki.page.more')} />} entries={entries} />
      {dialog === 'move' || dialog === 'copy' ? <MoveDialog mode={dialog} page={page} space={space} onClose={() => setDialog(null)} /> : null}
      {dialog === 'restrict' ? <RestrictionsDialog pageId={page.id} onClose={() => setDialog(null)} /> : null}
      {dialog === 'look' ? <LookDialog pageId={page.id} emoji={page.emoji} cover={page.cover} onClose={() => setDialog(null)} /> : null}
      {dialog === 'template' ? <TemplateDialog verb="post" url={`/wiki/pages/${page.id}/template`} defaultTitle={page.title} onClose={() => setDialog(null)} /> : null}
    </header>
  )
}
