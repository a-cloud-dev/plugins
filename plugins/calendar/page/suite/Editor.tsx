import { Button, Callout, Dialog, Form, Hotkey, RichText, Row, Select, SidePanel, Stack, TextField, useState } from '@a-cloud/ui'
import type { CalendarInfo, Link } from '@/engine/model'
import type { Occurrence } from '@/engine/occurrence'
import { isBackwards } from '@/state/editorDraft'
import { useEnv } from '@/state/env'
import { htmlOfPlain, isFormatted, plainOf } from '@/text/rich'
import type { Signal } from '@/theme/signal'
import { coloursOf, hexOf, OWN_COLOUR, shownColour } from './colours.ts'
import { EditorAlerts } from './EditorAlerts.tsx'
import { EditorFiles } from './EditorFiles.tsx'
import { EditorGuests } from './EditorGuests.tsx'
import { EditorRepeat } from './EditorRepeat.tsx'
import { EditorWhen, type EditProps } from './EditorWhen.tsx'
import { docOf, htmlOfDoc } from './rich.ts'
import type { Help } from './useBeside.tsx'
import type { EditorState, Written } from './useEditor.ts'

type Props = {
  written: Written
  editor: Pick<EditorState, 'set' | 'save' | 'leave' | 'stay' | 'discard' | 'isAsking'>
  help: Help
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  onFile: (link: Link) => void
  onCopy: (occurrence: Occurrence) => void
  onRemove: (occurrence: Occurrence) => void
}

const LONGEST = 500
const BUSY = ['busy', 'free'] as const
const PRIVACY = ['public', 'private', 'secret'] as const

function Description({ draft, set }: EditProps) {
  const { t } = useEnv()
  const [doc, setDoc] = useState(() => (draft.description === '' && draft.rich === null ? null : docOf(draft.rich ?? htmlOfPlain(draft.description))))
  const write = (next: typeof doc) => {
    const html = htmlOfDoc(next)
    setDoc(next)
    set({ description: plainOf(html), rich: isFormatted(html) ? html : null })
  }
  return <RichText variant="field" label={t('cal.description')} placeholder={t('cal.description.add')} value={doc} onChange={write} />
}

function Own({ draft, set, calendars, signals }: EditProps & Pick<Props, 'calendars' | 'signals'>) {
  const { t } = useEnv()
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const home = signals.get(draft.calendarId) ?? 'blue'
  return (
    <>
      <Row gap={2}>
        <Select label={t('cal.calendar')} value={draft.calendarId} options={writable.map(({ id, name }) => ({ value: id, label: name, signal: signals.get(id) ?? 'blue' }))} onChange={(calendarId) => set({ calendarId })} />
        <Select label={t('cal.color')} value={draft.color === null ? OWN_COLOUR : shownColour(draft.color)} options={coloursOf(home, t)} onChange={(chosen) => set({ color: hexOf(chosen) })} />
      </Row>
      <EditorAlerts minutes={draft.alerts} allDay={draft.allDay} onChange={(alerts) => set({ alerts })} />
      <Row gap={2}>
        <Select label={t('cal.status')} value={draft.busy} options={BUSY.map((value) => ({ value, label: t(`cal.${value}`) }))} onChange={(chosen) => set({ busy: BUSY.find((one) => one === chosen) ?? 'busy' })} />
        <Select label={t('cal.visibility')} value={draft.privacy} options={PRIVACY.map((value) => ({ value, label: t(`cal.visibility.${value}`) }))} onChange={(chosen) => set({ privacy: PRIVACY.find((one) => one === chosen) ?? 'public' })} />
      </Row>
    </>
  )
}

export function Editor({ written, editor, help, calendars, signals, onFile, onCopy, onRemove }: Props) {
  const { t } = useEnv()
  const { draft, base, isLost, isChanged, occurrence } = written
  const { set, save, leave } = editor
  const heading = t(base?.occurrenceId ? 'cal.edit' : 'cal.editor.new')
  const title = t('cal.editor.title')
  const answers = new Map(Object.values(occurrence?.fields.participants ?? {}).map(({ email, participationStatus }) => [email.toLowerCase(), participationStatus]))
  const menu = [{ id: 'copy', label: t('cal.duplicate'), icon: 'copy' as const }, { id: 'remove', label: t('cal.delete'), icon: 'trash' as const, danger: true, separator: true }]
  const choose = (id: string) => occurrence && (id === 'copy' ? onCopy(occurrence) : onRemove(occurrence))
  return (
    <SidePanel label={heading} actions={[{ id: 'save', label: t('cal.save'), primary: true, disabled: isBackwards(draft) }]} onAction={save} {...(occurrence ? { menu, onChoose: choose } : {})} onClose={() => leave()}>
      <Hotkey keys="mod+enter" label={t('cal.save')} onPress={save} />
      <Hotkey keys="escape" label={t('cal.cancel')} onPress={() => leave()} />
      <Form label={heading} onSubmit={save}>
        <Stack gap={4}>
          {isLost ? <Callout tone="danger" title={t('cal.editor.lost')} /> : null}
          {isChanged ? <Callout tone="warning" title={t('cal.editor.changed')} /> : null}
          <TextField variant="line" autoFocus label={title} placeholder={title} value={draft.title} maxLength={LONGEST} onChange={(next) => set({ title: next })} />
          <EditorWhen draft={draft} set={set} />
          <EditorRepeat draft={draft} set={set} />
          <EditorGuests draft={draft} set={set} help={help} answers={answers} />
          <TextField label={t('cal.location')} value={draft.location} maxLength={LONGEST} onChange={(location) => set({ location })} />
          <Description draft={draft} set={set} />
          <EditorFiles draft={draft} set={set} event={written.base?.occurrenceId?.split('#')[0] ?? null} onFile={onFile} />
          {draft.isAsGuest ? null : <Own draft={draft} set={set} calendars={calendars} signals={signals} />}
        </Stack>
      </Form>
      <Dialog title={t('cal.discard')} open={editor.isAsking} onClose={editor.stay}>
        <Row align="end" gap={2}>
          <Button onPress={editor.stay}>{t('cal.discard.stay')}</Button>
          <Button variant="filled" onPress={editor.discard}>{t('cal.discard.leave')}</Button>
        </Row>
      </Dialog>
    </SidePanel>
  )
}
