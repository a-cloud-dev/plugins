import { usePage } from '@inertiajs/react'
import type { WikiHome, WikiNode, WikiPageView, WikiSpaceView } from '@/types/api'

export type WikiFrame = { space: WikiSpaceView | null; spaces: WikiSpaceView[]; page: WikiPageView | null; tree: WikiNode[]; crumbs: WikiNode[] }

type Props = { space?: WikiSpaceView; spaces?: WikiSpaceView[]; home?: WikiHome; page?: WikiPageView; tree?: WikiNode[]; crumbs?: WikiNode[] }

export function useWikiFrame(): WikiFrame {
  const { props } = usePage<Props>()
  const spaces = props.spaces ?? props.home?.spaces ?? []
  return { space: props.space ?? null, spaces, page: props.page ?? null, tree: props.tree ?? [], crumbs: props.crumbs ?? [] }
}

export function canEdit(role: string | undefined): boolean {
  return role === 'edit' || role === 'admin'
}

export function canComment(role: string | undefined): boolean {
  return role === 'comment' || canEdit(role)
}
