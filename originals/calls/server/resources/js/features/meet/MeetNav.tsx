import { usePage } from '@inertiajs/react'
import { VideoIcon } from 'lucide-react'
import { NavItem } from '@/ui/NavItem'
import { useMeetT } from './messages'

export function MeetNav() {
  const t = useMeetT()
  const path = new URL(usePage().url, 'http://local').pathname
  return <NavItem href="/meet" icon={VideoIcon} label={t('meet.recent')} active={path === '/meet'} />
}
