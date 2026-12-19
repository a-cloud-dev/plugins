import { SpacesScreen } from '@/features/wiki'
import type { WikiSpaceView } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function Spaces(props: { spaces: WikiSpaceView[]; archived: WikiSpaceView[]; query: string }) {
  return <SpacesScreen {...props} />
}

Spaces.layout = wikiLayout
