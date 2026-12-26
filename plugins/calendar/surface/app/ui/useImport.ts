import { useRef } from 'react'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { calendarsApi } from '../data/calendars'
import { icsOfCsv } from '../data/csv'
import { useEnv } from '../state/env'

const NOTICE = 'import'

export function useImport() {
  const { t, reload, displayZone } = useEnv()
  const picker = useRef<HTMLInputElement>(null)
  const into = useRef<string | null>(null)
  const start = (id: string) => {
    into.current = id
    picker.current?.click()
  }
  const take = async (file: File) => {
    const id = into.current
    if (!id) return
    let reached = 0
    const progress = (percent: number) => {
      reached = percent
      notify(t('cal.import.running', { percent }), { id: NOTICE, durationMs: Infinity })
    }
    try {
      const text = await file.text()
      const { ics, skipped } = text.includes('BEGIN:VCALENDAR') ? { ics: text, skipped: 0 } : icsOfCsv(text, displayZone)
      const done = await calendarsApi.importFile(id, ics, progress)
      notify(t('cal.import.done', { added: done.added, updated: done.updated, skipped: done.skipped + skipped }), { id: NOTICE })
    } catch {
      notifyError(reached > 0 ? t('cal.import.stopped', { percent: reached }) : t('cal.import.failed'))
    }
    reload()
  }
  return { picker, start, take }
}
