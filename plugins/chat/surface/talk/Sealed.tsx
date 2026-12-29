import { textarea } from '@a-cloud/ui/surface'
import { useState, type ReactNode } from 'react'
import { reasonOf } from '../sealed/calls.ts'
import { LOST, OVER } from '../sealed/state.ts'
import { useLink } from './context.ts'
import { Icon } from './icons.tsx'
import { KeyBanner } from './KeyBanner.tsx'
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

function Doubted() {
  const { t, sealed: { state: { doubt }, desk, hall } } = useLink()
  if (doubt === null || hall === null) return null
  const { why, before, now } = doubt
  const told = (key: string) => t(`sealed.doubt.${why}${key}`).replaceAll('{before}', before || t('sealed.doubt.nobody')).replaceAll('{now}', now?.name ?? '')
  const goesOn = now ? <Press label={told('.yes')} onPress={async () => desk?.means(hall, now)} /> : null
  return <Note isAlert title={told('')} does={goesOn}>{told('.about')}</Note>
}

function Unsure({ children }: { children: ReactNode }) {
  const { t, data, sealed: { waves } } = useLink()
  if (data.kind !== 'direct') return <><p className="hint">{t('sealed.unsure.line')}</p>{children}</>
  return <Note title={t('sealed.unsure')} does={<Press label={t('sealed.unsure.yes')} onPress={async () => waves()} />}>{t('sealed.unsure.about')}</Note>
}

export function Before({ children }: { children: ReactNode }) {
  const { t, data, sealed: { state, desk, hall, verdict } } = useLink()
  const name = useName()
  const named = (key: string) => t(key).replaceAll('{name}', name)
  if (data.encrypted && hall === null) return <Note isAlert title={t('sealed.broken')}>{t('sealed.unloaded')}</Note>
  if (!data.encrypted && verdict === 'closed') return <Note isAlert title={t('sealed.betrayed.title')}>{t('sealed.betrayed.about')}</Note>
  if (hall === null) return verdict === 'unsure' ? <Unsure>{children}</Unsure> : children
  if (state.stage === 'opening') return <Note>{t('sealed.opening')}</Note>
  if (state.stage === 'broken') return <Broken />
  if (state.stage === 'stranger') return <NewDevice />
  if (state.asked !== hall.room) return <Note>{t('sealed.opening')}</Note>
  if (state.doubt) return <Doubted />
  const others = state.people.filter((one) => one.person !== hall.me)
  const other = others.find((one) => one.isOther)
  if (other) return <Note isAlert title={named('sealed.other.title')} does={<Press label={t('sealed.other.yes')} onPress={async () => desk?.accepts(other, hall)} />}>{named('sealed.other.about')}</Note>
  if (others.some((one) => !one.hasIdentity)) return <><KeyBanner /><Note title={named('sealed.absent.title')}>{named('sealed.absent.about')}</Note></>
  if (!data.canBegin) return <Note>{t('sealed.opening')}</Note>
  return <><KeyBanner />{children}</>
}
