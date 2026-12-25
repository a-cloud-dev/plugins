import { useState } from 'react'
import { UploadIcon, XIcon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { FilePicker } from '@/ui/FilePicker'
import { useEnv } from '../state/env'
import { useImport } from './useImport'

export function Welcome({ home }: { home: string }) {
  const { t } = useEnv()
  const { picker, start, take } = useImport()
  const [isClosed, setClosed] = useState(false)
  if (isClosed) return null
  return (
    <section aria-label={t('cal.welcome')} className="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-1 border-b border-border bg-muted px-4 py-2 text-sm">
      <p className="min-w-52 flex-1">
        <span className="font-medium">{t('cal.welcome')}</span> <span className="text-muted-foreground">{t('cal.welcome.how')}</span>
      </p>
      <Button compact variant="neutral" icon={UploadIcon} onClick={() => start(home)}>{t('cal.welcome.import')}</Button>
      <IconButton small icon={XIcon} label={t('cal.close')} onClick={() => setClosed(true)} />
      <FilePicker ref={picker} accept=".ics,.csv,text/calendar,text/csv" onFiles={(files) => files[0] && take(files[0])} />
    </section>
  )
}
