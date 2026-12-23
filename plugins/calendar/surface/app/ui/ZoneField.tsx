import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Combobox } from '@/ui/kit'
import { MS_DAY, MS_MINUTE, zoneTable } from '../engine/time'
import { intervalFromDraft, type EditorDraft } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { zoneOptions } from '../state/zones'

type Props = { draft: EditorDraft; onChange: (zone: string | null) => void }

export function ZoneField({ draft, onChange }: Props) {
  const { t, fmt, locale, displayZone } = useEnv()
  const [isOpen, setOpen] = useState(draft.zone !== null)
  const zone = draft.zone ?? displayZone
  const ms = zoneTable(zone).localToInstant(intervalFromDraft(draft).start * MS_MINUTE)
  if (!isOpen) return <Button compact aria-label={t('cal.zone')} onClick={() => setOpen(true)}>{zone.replaceAll('_', ' ')}</Button>
  const day = Math.floor(zoneTable(displayZone).instantToLocal(ms) / MS_DAY)
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Combobox label={t('cal.zone')} width={260} value={zone} options={zoneOptions(ms, locale, fmt)} onChange={(next) => onChange(next === displayZone ? null : next)} />
      {draft.zone === null ? null : <span className="text-sm text-muted-foreground">{t('cal.zone.here', { time: `${fmt.weekdayShort(day)} ${fmt.time(ms)}` })}</span>}
    </div>
  )
}
