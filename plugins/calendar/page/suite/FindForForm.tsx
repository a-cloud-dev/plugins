import { Hotkey } from '@a-cloud/ui'
import { intervalFromDraft } from '@/state/editorDraft'
import { useEnv } from '@/state/env'
import { spanOfInterval } from '@/schedule/items'
import type { Interval } from '@/schedule/types'
import { FindTime } from './FindTime.tsx'
import type { EditorState, Written } from './useEditor.ts'
import type { FindTime as Found } from './useFindTime.ts'

type Props = { written: Written; editor: Pick<EditorState, 'set' | 'place'>; found: Found; isBySide: boolean; onTake: (interval: Interval) => void; onClose: () => void }

export function FindForForm({ written: { draft }, editor, found, isBySide, onTake, onClose }: Props) {
  const { t, displayZone } = useEnv()
  const change: Found['change'] = ({ guests, minutes, ...rest }) => {
    const interval = intervalFromDraft(draft)
    if (guests) editor.set({ guests: [...guests] })
    if (minutes) editor.place(spanOfInterval({ ...interval, end: interval.start + minutes }, draft.zone ?? displayZone))
    if (rest.isLate !== undefined) found.change(rest)
  }
  return (
    <>
      <Hotkey keys="escape" label={t('cal.cancel')} onPress={onClose} />
      <FindTime found={{ ...found, change }} isBySide={isBySide} event={draft.title.trim() || t('cal.noTitle')} onPick={({ startMs }) => onTake(found.intervalOf(startMs))} onClose={onClose} />
    </>
  )
}
