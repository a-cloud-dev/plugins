import { DockWindow, Text, Toast, useEffect, useT } from '@a-cloud/ui'
import { saidOf, useTeller, type Teller } from '../shared/act.ts'
import { fill, headline, soon } from '../shared/format.ts'
import { useCompose } from '../state/useCompose.ts'
import { useOpener } from '../state/useOpener.ts'
import { useWindows, type Gone, type Item, type Thrown, type Windows } from '../state/windows.ts'
import { Questions, SendKey, useGo } from './Sending.tsx'
import { Heads, Words } from './WritingFields.tsx'
import { WritingFoot } from './WritingFoot.tsx'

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
    onDiscard: (start) => windows.threw({ start, frame }),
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
      title={headline(writing.subject) || t(`compose.${writing.title}`)}
      size={size}
      unsaved={state === 'dirty' || state === 'saving' || !isKnown}
      keep={{ to: windows.here }}
      onSize={(next) => windows.change(id, { size: next })}
      onClose={() => void compose.close().then((closed) => (closed ? done() : undefined))}
    >
      <Heads frame={frame} compose={compose} writing={writing} isRefused={sending.isRefused} />
      <Words compose={compose} writing={writing} />
      <Text tone="muted" size="small">{state === 'clean' ? '' : t(`draft.${state}`)}</Text>
      {size === 'small' ? null : <SendKey sending={sending} teller={teller} />}
      <Questions sending={sending} />
      <WritingFoot frame={frame} compose={compose} teller={teller} writing={writing} sending={sending} onDiscard={() => void compose.discard().then((gone) => (gone ? done() : undefined))} />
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

function useThrown(thrown: Thrown, teller: Teller, windows: Windows) {
  const t = useT()
  useEffect(() => {
    if (!thrown) return
    const run = async () => {
      windows.open(thrown.frame, thrown.start)
      return true
    }
    teller.offer({ words: t('did.discard.one'), run, seconds: LATER_SECONDS })
  }, [thrown])
}

export function ComposeWindows() {
  const t = useT()
  const teller = useTeller()
  const windows = useWindows()
  const { message, undo } = teller
  useSent(windows.gone, teller, windows)
  useThrown(windows.thrown, teller, windows)
  return (
    <>
      {windows.items.map((item) => (
        <ComposeWindow key={item.id} item={item} teller={teller} windows={windows} />
      ))}
      {message === '' ? null : <Toast message={message} />}
      {undo && message === '' ? <Toast key={undo.at} message={saidOf(undo)} action={t('undo')} onAction={() => void teller.takeBack(undo)} second={undo.also?.words} onSecond={() => void undo.also?.run()} /> : null}
    </>
  )
}
