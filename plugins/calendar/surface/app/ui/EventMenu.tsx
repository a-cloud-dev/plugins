import { MoreVerticalIcon } from 'lucide-react'
import { IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { useEnv } from '../state/env'
import { eventEntries, type EventEntriesProps } from './eventEntries'

export function EventMenu(props: EventEntriesProps) {
  const env = useEnv()
  const entries = eventEntries(env, props)
  if (entries.length === 0) return null
  return <Menu align="end" trigger={<IconButton small icon={MoreVerticalIcon} label={env.t('cal.more')} />} entries={entries} />
}
