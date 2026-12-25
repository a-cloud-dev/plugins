import { useState } from 'react'
import { XIcon } from 'lucide-react'
import { useUnsaved } from '@/host/useUnsaved'
import { Button, IconButton } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { InlineInput, Properties } from '@/ui/kit'
import { useGuestTimes } from '../data/useGuestTimes'
import type { CalendarInfo } from '../engine/model'
import { isBackwards, type EditorDraft } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { DiscardDialog } from './DiscardDialog'
import { EditorDetails, Repeat } from './EditorDetails'
import { EditorTimes } from './EditorTimes'
import { GuestFields } from './GuestFields'
import { onEnter } from './keys'

type Props = {
  draft: EditorDraft
  base: EditorDraft | null
  isLost: boolean
  isChanged: boolean
  calendars: readonly CalendarInfo[]
  onChange: (draft: EditorDraft) => void
  onSave: () => void
  onClose: () => void
}

export function EventEditor({ draft, base, isLost, isChanged, calendars, onChange, onSave, onClose }: Props) {
  const { t } = useEnv()
  const [isLeaving, setLeaving] = useState(false)
  const [first] = useState(() => JSON.stringify(base ?? draft))
  const set = (patch: Partial<EditorDraft>) => onChange({ ...draft, ...patch })
  const isNew = draft.occurrenceId === null
  const isTouched = JSON.stringify(draft) !== first || (isNew && draft.title.trim() !== '')
  useUnsaved(isTouched)
  const leave = () => (isTouched ? setLeaving(true) : onClose())
  const heading = isNew ? t('cal.details') : t('cal.edit')
  const title = t('cal.editor.title')
  const isWrong = isBackwards(draft)
  const times = useGuestTimes(draft, base)
  const save = <Button variant="filled" disabled={isWrong} onClick={onSave}>{t('cal.save')}</Button>
  const phoneBar = <><IconButton icon={XIcon} label={t('cal.cancel')} onClick={leave} />{save}</>
  const actions = <><Button onClick={leave}>{t('cal.cancel')}</Button>{save}</>
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : leave())} title={heading} hideTitle width={960} fullOnPhone phoneBar={phoneBar} actions={actions}>
      <div role="form" aria-label={heading} className="flex flex-col gap-4" onKeyDown={onEnter(() => (isWrong ? undefined : onSave()))}>
        {isLost ? <p role="alert" className="rounded-md bg-destructive/10 px-3 py-2 text-sm">{t('cal.editor.lost')}</p> : null}
        {isChanged ? <p role="status" className="rounded-md bg-muted px-3 py-2 text-sm">{t('cal.editor.changed')}</p> : null}
        <InlineInput autoFocus label={title} placeholder={title} variant="title" height={40} width="100%" value={draft.title} onChange={(event) => set({ title: event.target.value })} />
        <div className="grid gap-x-8 gap-y-4 min-[900px]:grid-cols-[minmax(0,1fr)_18rem] min-[900px]:grid-rows-[auto_1fr]">
          <Properties>
            <EditorTimes draft={draft} set={set} />
            <Repeat draft={draft} set={set} />
          </Properties>
          <div className="min-[900px]:col-start-2 min-[900px]:row-span-2 min-[900px]:row-start-1">
            <GuestFields guests={draft.guests} rights={draft.isAsGuest ? null : draft} times={times} onChange={(guests) => set({ guests })} onRights={set} />
          </div>
          <Properties top>
            <EditorDetails draft={draft} set={set} calendars={calendars} />
          </Properties>
        </div>
      </div>
      {isLeaving ? <DiscardDialog onStay={() => setLeaving(false)} onLeave={onClose} /> : null}
    </Dialog>
  )
}
