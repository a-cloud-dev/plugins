import { useState } from 'react'
import { XIcon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { Combobox } from '@/ui/kit'
import { MS_DAY, MS_MINUTE, zoneTable } from '../engine/time'
import { intervalFromDraft, isBackwards, zonesOf, type EditorDraft } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { zoneOptions } from '../state/zones'

type Props = { draft: EditorDraft; onChange: (zones: Pick<EditorDraft, 'zone' | 'endZone'>) => void }

function Here({ ms }: { ms: number }) {
  const { t, fmt, displayZone } = useEnv()
  const day = Math.floor(zoneTable(displayZone).instantToLocal(ms) / MS_DAY)
  return <span className="text-sm text-muted-foreground">{t('cal.zone.here', { time: `${fmt.weekdayShort(day)} ${fmt.time(ms)}` })}</span>
}

function EndZone({ draft, onChange }: Props) {
  const { t, fmt, locale, displayZone } = useEnv()
  const zone = draft.zone ?? displayZone
  const [isOpen, setOpen] = useState(draft.endZone !== null)
  if (!isOpen) return <Button compact onClick={() => setOpen(true)}>{t('cal.zone.other')}</Button>
  const ms = zoneTable(zone).localToInstant(intervalFromDraft(draft).end * MS_MINUTE)
  const close = () => {
    setOpen(false)
    onChange(zonesOf(zone, null, displayZone))
  }
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Combobox label={t('cal.zone.end')} width={260} value={draft.endZone ?? zone} options={zoneOptions(ms, locale, fmt)} onChange={(next) => onChange(zonesOf(zone, next, displayZone))} />
      <IconButton small icon={XIcon} label={t('cal.zone.same')} onClick={close} />
      {draft.endZone === null || isBackwards(draft) ? null : <Here ms={ms} />}
    </div>
  )
}

export function ZoneField({ draft, onChange }: Props) {
  const { t, fmt, locale, displayZone } = useEnv()
  const [isOpen, setOpen] = useState(draft.zone !== null)
  const zone = draft.zone ?? displayZone
  const ms = zoneTable(zone).localToInstant(intervalFromDraft(draft).start * MS_MINUTE)
  if (!isOpen) return <Button compact aria-label={`${t('cal.zone')}: ${zone.replaceAll('_', ' ')}`} onClick={() => setOpen(true)}>{zone.replaceAll('_', ' ')}</Button>
  return (
    <div className="flex flex-col items-start gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <Combobox label={t('cal.zone')} width={260} value={zone} options={zoneOptions(ms, locale, fmt)} onChange={(next) => onChange(zonesOf(next, draft.endZone, displayZone))} />
        {zone === displayZone ? null : <Here ms={ms} />}
      </div>
      <EndZone draft={draft} onChange={onChange} />
    </div>
  )
}
