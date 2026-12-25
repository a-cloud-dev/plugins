import { DockWindow, IconButton, Row, Spacer, Text, Toast, useEffect, useT } from '@a-cloud/ui'
import { useTeller, type Teller } from '../shared/act.ts'
import { fill, soon } from '../shared/format.ts'
import { useCompose } from '../state/useCompose.ts'
import { useOpener } from '../state/useOpener.ts'
import { useWindows, type Gone, type Item, type Windows } from '../state/windows.ts'
import { Extras } from './Extras.tsx'
import { Later, Questions, SendButton, SendKey, useGo } from './Sending.tsx'
import { Attach, Heads, Words } from './WritingFields.tsx'

const LATER_SECONDS = 10

function ComposeWindow({ item, teller, windows }: { item: Item; teller: Teller; windows: Windows }) {
  const t = useT()
  const { frame, id, size } = item
  const done = () => windows.close(id)
  const compose = useCompose({
    frame,
    teller,
    refresh: windows.stir,
    begun: item,
    onSent: (answer) => {
      windows.sent({ answer, frame })
      done()
    },
  })
  const { writing, state } = compose
  const sending = useGo(compose, writing)
  const draft = writing?.draft ?? item.draft
  const isKnown = draft === item.draft
  useEffect(() => {
    if (!isKnown) windows.change(id, { draft, line: writing?.line ?? '' })
  }, [draft])
  if (!writing) return null
  return (
    <DockWindow
      title={writing.subject || t(`compose.${writing.title}`)}
      size={size}
      unsaved={state === 'dirty' || state === 'saving' || !isKnown}
      keep={{ to: windows.here }}
      onSize={(next) => windows.change(id, { size: next })}
      onClose={() => void compose.close().then((closed) => (closed ? done() : undefined))}
    >
      <Heads frame={frame} compose={compose} writing={writing} isRefused={sending.isRefused} />
      <Words compose={compose} writing={writing} />
      <Row gap={2}>
        <SendButton sending={sending} />
        <Later sending={sending} />
        <Attach compose={compose} />
        <Extras frame={frame} compose={compose} teller={teller} writing={writing} />
        <Spacer />
        <IconButton icon="trash" label={t('draft.discard')} onPress={() => void compose.discard().then((gone) => (gone ? done() : undefined))} />
      </Row>
      <Text tone="muted" size="small">{state === 'clean' ? '' : t(`draft.${state}`)}</Text>
      {size === 'small' ? null : <SendKey sending={sending} teller={teller} />}
      <Questions sending={sending} />
    </DockWindow>
  )
}

function useSent(gone: Gone, teller: Teller, windows: Windows) {
  const t = useT()
  const opener = useOpener(teller, windows)
  useEffect(() => {
    if (!gone) return
    const { answer, frame } = gone
    const { scheduled, send_at, submission } = answer
    const run = async () => {
      if (!(await opener.callBack(frame, submission))) return false
      windows.stir()
      return true
    }
    const seconds = Math.max(answer.undo_seconds - 1, 1)
    teller.offer({
      words: scheduled ? fill(t('sent.later'), { when: soon(t, send_at) }) : t('sent'),
      run,
      seconds: scheduled ? LATER_SECONDS : seconds,
      until: scheduled ? new Date(send_at).getTime() : Date.now() + seconds * 1000,
    })
  }, [gone])
}

export function ComposeWindows() {
  const t = useT()
  const teller = useTeller()
  const windows = useWindows()
  const { message, undo } = teller
  useSent(windows.gone, teller, windows)
  return (
    <>
      {windows.items.map((item) => (
        <ComposeWindow key={item.id} item={item} teller={teller} windows={windows} />
      ))}
      {message === '' ? null : <Toast message={message} />}
      {undo && message === '' ? <Toast key={undo.at} message={undo.words} action={t('undo')} onAction={() => void teller.takeBack(undo)} /> : null}
    </>
  )
}
