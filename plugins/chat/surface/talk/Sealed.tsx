import { textarea } from '@a-cloud/ui/surface'
import { useEffect, useState, type ReactNode } from 'react'
import type { Made } from '../sealed/keys.ts'
import { reasonOf } from '../sealed/calls.ts'
import { LOST, OVER } from '../sealed/desk.ts'
import { Refused } from '../sealed/post.ts'
import { codeOf } from '../sealed/shelf.ts'
import { useCopy, useLink } from './context.ts'
import { RELAYED } from './keys.ts'
import { Icon } from './icons.tsx'
import { Pairing } from './Pairing.tsx'

const UNLOADED = new Set(['library', 'offline'])

type NoteProps = { title?: string; children: ReactNode; does?: ReactNode; isAlert?: boolean }

export const Note = ({ title, children, does, isAlert = false }: NoteProps) => (
  <div className="sealed-note" role={isAlert ? 'alert' : 'status'}>
    <Icon name="lock" />
    <div>{title ? <b>{title}</b> : null}<p>{children}</p></div>
    {does ? <div className="row end">{does}</div> : null}
  </div>
)

type PressProps = { label: string; onPress: () => Promise<unknown>; isStrong?: boolean }

export function Press({ label, onPress, isStrong = false }: PressProps) {
  const { tell, t } = useLink()
  const [isBusy, setBusy] = useState(false)
  const press = () => {
    setBusy(true)
    onPress().catch((error: unknown) => tell('say', reasonOf(error, t))).finally(() => setBusy(false))
  }
  return <button type="button" className={`button${isStrong ? ' strong' : ''}`} disabled={isBusy} onClick={press}>{label}</button>
}

export function useName(): string {
  const { data } = useLink()
  const other = data.sealed?.people.find((one) => one.id !== data.sealed?.me)
  return (other?.name ?? data.title).split(' ')[0] ?? ''
}

function RecoveryKey({ made, onDone }: { made: Made; onDone: () => void }) {
  const { t, sealed, around } = useLink()
  const copy = useCopy()
  const [stage, setStage] = useState<'shown' | 'keeps' | 'failed'>('shown')
  const keeps = async () => {
    setStage('keeps')
    await sealed.desk?.savesRecovery(made).then(onDone, (error: unknown) => {
      setStage('failed')
      if (codeOf(error) !== 'voidKey') return
      onDone()
      throw error
    })
  }
  const saves = async (take: () => Promise<void> | void) => {
    await take()
    await keeps()
  }
  const asFile = () =>
    around.download(t('sealed.key.file'), new Blob([`${t('sealed.key.about')}\n\n${made.key}\n`], { type: 'text/plain' })).catch(() => {
      throw new Refused('noFile')
    })
  if (stage === 'keeps') return <Note title={t('sealed.key.title')}>{t('sealed.key.keeping')}</Note>
  if (stage === 'failed') return <Note isAlert title={t('sealed.key.unkept')} does={<Press isStrong label={t('sealed.again')} onPress={keeps} />}>{t('sealed.key.unkeptHow')}</Note>
  return (
    <Note title={t('sealed.key.title')} does={<><Press label={t('sealed.key.copy')} onPress={() => saves(() => copy(made.key, 'sealed.key.copied'))} /><Press isStrong label={t('sealed.key.save')} onPress={() => saves(asFile)} /></>}>
      {t('sealed.key.where')} <code className="sealed-key" tabIndex={0}>{made.key}</code>
    </Note>
  )
}

export function KeyBanner() {
  const { t, sealed: { state, desk } } = useLink()
  const [made, setMade] = useState<Made | null>(null)
  const makes = async () => setMade((await desk?.makesRecovery()) ?? null)
  useEffect(() => {
    const relayed = (event: Event) => (event instanceof CustomEvent && event.detail === 'newKey' ? void makes().catch(() => undefined) : undefined)
    addEventListener(RELAYED, relayed)
    return () => removeEventListener(RELAYED, relayed)
  }, [desk])
  if (state.pairing) return <Pairing pairing={state.pairing} />
  if (made) return <RecoveryKey made={made} onDone={() => setMade(null)} />
  if (state.isSaved) return null
  return <Note title={t('sealed.key.title')} does={<Press isStrong label={t('sealed.key.show')} onPress={makes} />}>{t('sealed.key.without')}</Note>
}

function NewDevice() {
  const { t, around, sealed: { state, desk } } = useLink()
  if (state.pairing) return <Pairing pairing={state.pairing} />
  const enter = async (error = '', typed = ''): Promise<void> => {
    const answer = await around.dialog({ title: t('sealed.new.key'), description: t('sealed.new.keyHow'), confirm: t('sealed.new.open'), fields: { key: textarea(t('sealed.new.keyLabel'), { value: typed, required: true, maxLength: 200 }) }, ...(error === '' ? {} : { errors: { key: error } }) })
    if (answer) await desk?.comesBack(answer.values.key.trim()).catch((why: unknown) => enter(reasonOf(why, t), answer.values.key))
  }
  const anew = async () => {
    const answer = await around.dialog({ title: t('sealed.new.anewTitle'), description: t('sealed.new.anewAbout'), confirm: t('sealed.new.anew'), danger: true, fields: {} })
    if (answer) await desk?.beginsAnew()
  }
  const does = <><Press label={t('sealed.new.anew')} onPress={anew} /><Press label={t('sealed.new.other')} onPress={async () => desk?.pairs((keys) => keys.asksDevice())} /><Press isStrong label={t('sealed.new.key')} onPress={() => enter()} /></>
  return <Note title={t('sealed.new.title')} does={does}>{t('sealed.new.about')}</Note>
}

function Broken() {
  const { t, sealed: { state: { why }, desk } } = useLink()
  if (LOST.has(why)) return <Note isAlert title={t('sealed.lost')} does={<Press isStrong label={t('sealed.lost.on')} onPress={async () => desk?.startsOver()} />}>{t(`sealed.why.${why}`)}</Note>
  const again = why === OVER ? null : <Press label={t('sealed.again')} onPress={async () => desk?.begin()} />
  return <Note isAlert title={t('sealed.broken')} does={again}>{UNLOADED.has(why) ? t('sealed.unloaded') : reasonOf({ code: why }, t)}</Note>
}

export function Before({ children }: { children: ReactNode }) {
  const { t, data, sealed: { state, desk, hall, isBetrayed } } = useLink()
  const name = useName()
  const named = (key: string) => t(key).replaceAll('{name}', name)
  if (isBetrayed) return <Note isAlert title={t('sealed.betrayed.title')}>{named('sealed.betrayed.about')}</Note>
  if (data.encrypted && hall === null) return <Note isAlert title={t('sealed.broken')}>{t('sealed.unloaded')}</Note>
  if (hall === null) return children
  if (state.stage === 'opening') return <Note>{t('sealed.opening')}</Note>
  if (state.stage === 'broken') return <Broken />
  if (state.stage === 'stranger') return <NewDevice />
  const others = state.people.filter((one) => one.person !== hall.me)
  const other = others.find((one) => one.isOther)
  if (other) return <Note isAlert title={named('sealed.other.title')} does={<Press isStrong label={t('sealed.other.yes')} onPress={async () => desk?.accepts(other.person, hall.people)} />}>{named('sealed.other.about')}</Note>
  if (others.some((one) => !one.hasIdentity)) return <><KeyBanner /><Note title={named('sealed.absent.title')}>{named('sealed.absent.about')}</Note></>
  if (!data.canBegin) return <Note>{t('sealed.opening')}</Note>
  return <><KeyBanner />{children}</>
}
