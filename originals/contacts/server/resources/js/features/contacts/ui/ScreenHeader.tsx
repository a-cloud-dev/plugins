import type { ReactNode } from 'react'
import { PageTitle } from '@/ui/AppHeader'
import { IconButton } from '@/ui/Button'
import { useContacts } from '../state/context'
import { listView } from '../model/route'
import { ArrowLeftIcon } from 'lucide-react'

type Props = { title: ReactNode; back?: () => void; actions?: ReactNode; children?: ReactNode }

export function ScreenHeader({ title, back, actions, children }: Props) {
  const { t } = useContacts()
  return (
    <div className="sticky top-0 z-10 flex h-toolbar shrink-0 items-center gap-3 border-b border-border bg-background px-4 md:px-6">
      {back ? <IconButton small icon={ArrowLeftIcon} label={t('con.back')} onClick={back} /> : null}
      <PageTitle size="base" className={children ? 'min-w-0 truncate max-sm:hidden' : 'min-w-0 truncate'}>
        {title}
      </PageTitle>
      {children}
      <div className="ml-auto flex shrink-0 items-center gap-2">{actions}</div>
    </div>
  )
}

export function useBackToList(): () => void {
  const { go } = useContacts()
  return () => go(listView())
}
