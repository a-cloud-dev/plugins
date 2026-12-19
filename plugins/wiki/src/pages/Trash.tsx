import { TrashScreen } from '@/features/wiki'
import type { WikiNode, WikiSpaceView, WikiTrashEntry } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function Trash(props: { space: WikiSpaceView; trashed: WikiTrashEntry[]; archived: WikiTrashEntry[]; tree: WikiNode[] }) {
  return <TrashScreen {...props} />
}

Trash.layout = wikiLayout
