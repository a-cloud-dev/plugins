import { Hotkey, Toast, useAct, useFormat, useState, useT, useVisit, type Act } from '@a-cloud/ui'
import type { Done, Patch } from './types.ts'

type Offer = { label: string; run: () => Promise<void> }
type Told = { message: string; step: string; seat: number; offer: Offer | undefined; isRefused: boolean }

export type Deeds = {
  act: Act
  busy: boolean
  change: (seat: number, patch: Patch, message: string, options?: { day?: string; offer?: Offer | undefined }) => Promise<boolean>
  add: (patch: Patch, message: string, day?: string) => Promise<number | undefined>
  remove: (seat: number, message: string) => Promise<boolean>
  own: (values: { phone: string; place: string }, message: string) => Promise<boolean>
  told: Told
  undo: () => Promise<void>
  close: () => void
}

const NOTHING: Told = { message: '', step: '', seat: 0, offer: undefined, isRefused: false }

export function useDeeds(chart: number, here: string): Deeds {
  const act = useAct()
  const visit = useVisit()
  const t = useT()
  const { fill, when } = useFormat()
  const [told, tell] = useState<Told>(NOTHING)
  const renew = () => visit('get', here, undefined, { only: ['frame', 'columns', 'card', 'steps', 'ahead'], background: true })
  const send = async (method: 'post' | 'put' | 'delete', path: string, data: object | undefined, message: string, day = '', offer?: Offer) => {
    tell(NOTHING)
    act.say('')
    const done = await act.ask<Done>(method, path, data)
    if (!done) return undefined
    await renew()
    const isLater = done.planned !== null
    tell({ message: isLater ? fill('later.done', { day: when(day, 'date') }) : message, step: done.step, seat: done.seat, offer: isLater ? undefined : offer, isRefused: false })
    return done
  }
  const seatPath = (seat: number) => `/c/${chart}/seats/${seat}`
  const undo = async () => {
    const { step, seat } = told
    if (step === '') return
    const undone = await act.ask('post', `/c/${chart}/undo`, { step })
    await renew()
    tell(undone === undefined ? { ...NOTHING, seat, isRefused: true } : { ...NOTHING, message: t('undo.done') })
  }
  return {
    act,
    busy: act.busy,
    told,
    undo,
    close: () => tell(NOTHING),
    change: async (seat, patch, message, { day = '', offer } = {}) => (await send('put', seatPath(seat), { patch, day }, message, day, offer)) !== undefined,
    add: async (patch, message, day = '') => (await send('post', `/c/${chart}/seats`, { patch, day }, message, day))?.seat,
    remove: async (seat, message) => (await send('delete', seatPath(seat), undefined, message)) !== undefined,
    own: async (values, message) => (await send('put', `/c/${chart}/me`, values, message)) !== undefined,
  }
}

export function DeedsTold({ deeds, onShow }: { deeds: Deeds; onShow?: ((seat: number) => void) | undefined }) {
  const t = useT()
  const { told, act } = deeds
  if (act.message !== '') {
    const isShown = told.isRefused && told.seat > 0 && onShow !== undefined
    return <Toast message={act.message} action={isShown ? t('undo.newest') : undefined} onAction={isShown ? () => onShow(told.seat) : undefined} />
  }
  if (told.message === '') return null
  const canUndo = told.step !== ''
  return (
    <>
      <Toast message={told.message} action={canUndo ? t('undo') : undefined} onAction={canUndo ? () => void deeds.undo() : undefined} second={told.offer?.label} onSecond={told.offer ? () => void told.offer?.run() : undefined} />
      {canUndo ? <Hotkey keys="mod+z" label={t('undo')} onPress={() => void deeds.undo()} /> : null}
    </>
  )
}
