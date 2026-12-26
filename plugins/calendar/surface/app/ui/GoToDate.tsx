import { useRef, useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { DateField } from '@/ui/kit'
import { dayOfIso, formatLocalDate } from '../engine/time'
import { useEnv } from '../state/env'
import { onEnter } from './keys'

type Props = { day: number; onGo: (day: number) => void; onClose: () => void }

export function GoToDate({ day, onGo, onClose }: Props) {
  const { t, locale } = useEnv()
  const [date, setDate] = useState<string | null>(formatLocalDate(day))
  const typed = useRef(date)
  const change = (next: string | null) => {
    typed.current = next
    setDate(next)
  }
  const go = () => {
    if (typed.current === null) return
    onGo(dayOfIso(typed.current))
    onClose()
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('cal.goto')}
      width={360}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" disabled={date === null} onClick={go}>
            {t('cal.goto.go')}
          </Button>
        </>
      }
    >
      <div onKeyDown={onEnter(go)}>
        <DateField locale={locale} label={t('cal.goto.date')} openLabel={t('cal.goto.date')} value={date} onChange={change} />
      </div>
    </Dialog>
  )
}
