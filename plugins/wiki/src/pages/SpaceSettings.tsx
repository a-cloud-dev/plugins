import { SettingsScreen } from '@/features/wiki'
import type { WikiGrant, WikiSpaceView, WikiTemplate } from '@/types/api'
import { wikiLayout } from '@/layouts/WikiLayout'

export default function SpaceSettings(props: { space: WikiSpaceView; grants: WikiGrant[]; templates: WikiTemplate[] }) {
  return <SettingsScreen {...props} />
}

SpaceSettings.layout = wikiLayout
