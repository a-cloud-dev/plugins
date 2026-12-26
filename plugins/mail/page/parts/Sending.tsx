import { Button, Dialog, Hotkey, Menu, Row, useState, useT } from '@a-cloud/ui'
import type { Teller } from '../shared/act.ts'
import { soon } from '../shared/format.ts'
import { departures } from '../shared/moments.ts'
import { isAddress } from '../shared/people.ts'
import type { Compose } from '../state/useCompose.ts'
import { useWindows } from '../state/windows.ts'
import { forgotFile, type Writing } from '../state/writing.ts'
import { MomentDialog } from './MomentDialog.tsx'

type Asking = '' | 'subject' | 'file' | 'moment'
export type Go = { asking: Asking; ask: (asking: Asking) => void; go: (at: Date | null, checked?: boolean) => void; later: Date | null; isRefused: boolean }

export function useGo(compose: Compose, writing: Writing | null): Go {
  const [asking, ask] = useState<Asking>('')
  const [later, setLater] = useState<Date | null>(null)
  const [isTried, setTried] = useState(false)
  const everyone = writing ? [...writing.to, ...writing.cc, ...writing.bcc] : []
  const isWrong = everyone.length === 0 || everyone.some((one) => !isAddress(one.address))
  const go = (at: Date | null, checked = false) => {
    if (!writing) return
    setTried(isWrong)
    if (isWrong) return
    setLater(at)
    if (!checked && forgotFile(writing, compose.fileCount())) return ask('file')
    if (!checked && writing.subject.trim() === '') return ask('subject')
    ask('')
    void compose.send(at)
  }
  return { asking, ask, go, later, isRefused: isTried && isWrong }
}

export function Later({ sending }: { sending: Go }) {
  const t = useT()
  const moments = departures(t)
  const items: Parameters<typeof Menu>[0]['items'] = [...moments.map(({ id, label, at }) => ({ id, label: `${label} · ${soon(t, at.toISOString())}` })), { id: 'other', label: t('when.other'), separator: true }]
  return <Menu label={t('send.later')} icon="clock" items={items} onChoose={(id) => (id === 'other' ? sending.ask('moment') : sending.go(moments.find((one) => one.id === id)?.at ?? null))} />
}

export function SendKey({ sending, teller }: { sending: Go; teller: Teller }) {
  const t = useT()
  const { isAlone } = useWindows()
  return <Hotkey keys="mod+enter" label={t('send')} onPress={() => (isAlone ? sending.go(null) : teller.say(t('send.which')))} />
}

export function Questions({ sending }: { sending: Go }) {
  const t = useT()
  const { asking, ask, go, later } = sending
  return (
    <>
      {asking === 'moment' ? <MomentDialog title={t('send.later')} done={t('send.plan')} onChoose={(at) => go(at)} onClose={() => ask('')} /> : null}
      {asking === 'subject' || asking === 'file' ? (
        <Dialog title={t(`ask.${asking}`)} description={t(`ask.${asking}.why`)} open onClose={() => ask('')}>
          <Row gap={2} align="end">
            <Button variant="text" onPress={() => ask('')}>{t('ask.back')}</Button>
            <Button variant="filled" onPress={() => go(later, true)}>{t('ask.send')}</Button>
          </Row>
        </Dialog>
      ) : null}
    </>
  )
}

export function SendButton({ sending }: { sending: Go }) {
  const t = useT()
  return <Button variant="filled" onPress={() => sending.go(null)}>{t('send')}</Button>
}
