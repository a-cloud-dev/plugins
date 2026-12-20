import { useState } from 'react'
import { useT } from '@/i18n'
import { useIntent } from '@/features/connect/light'
import { useAppPrimary, useAppSettings } from '@/ui/hooks/appBar'
import { useContributeNewEntries } from '@/ui/hooks/newEntries'
import { visit } from '../data/api'
import { NewPageDialog } from '../dialogs/NewPageDialog'
import { NewSpaceDialog } from '../dialogs/NewSpaceDialog'
import { canEdit, useWikiFrame } from '../model/context'
import { FilePlusIcon, FolderPlusIcon } from 'lucide-react'

export function WikiCreate() {
  const t = useT()
  const { space, spaces, page } = useWikiFrame()
  const [modal, setModal] = useState<{ kind: 'page' | 'space'; title: string } | null>(null)
  const inSpace = space !== null && canEdit(space.role) && !space.archived
  const writableSpaces = spaces.filter((entry) => canEdit(entry.role) && !entry.archived)
  const canCreatePage = inSpace || writableSpaces.length > 0
  useAppPrimary(
    canCreatePage
      ? { label: t('wiki.page.new'), icon: FilePlusIcon, run: () => setModal({ kind: 'page', title: '' }) }
      : { label: t('wiki.space.new'), icon: FolderPlusIcon, run: () => setModal({ kind: 'space', title: '' }) },
  )
  useAppSettings(space && space.role === 'admin' ? () => visit(`/wiki/spaces/${space.key}/settings`) : null)
  useIntent('wiki', (intent) => setModal({ kind: canCreatePage ? 'page' : 'space', title: intent.title ?? '' }))
  useContributeNewEntries('wiki', canCreatePage ? [{ id: 'wiki-page', label: t('wiki.page.new'), icon: FilePlusIcon, onSelect: () => setModal({ kind: 'page', title: '' }) }] : [])
  return (
    <>
      {modal?.kind === 'page' && canCreatePage ? <NewPageDialog key={modal.title} space={inSpace ? space : null} spaces={writableSpaces} parent={page?.id ?? null} initialTitle={modal.title} onClose={() => setModal(null)} /> : null}
      {modal?.kind === 'space' ? <NewSpaceDialog onClose={() => setModal(null)} /> : null}
    </>
  )
}
