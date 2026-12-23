import { useLink, useStartCall } from './context.ts'
import { Face } from './Face.tsx'
import { Icon } from './icons.tsx'
import { useTone } from './useTone.ts'

export function Ring() {
  const { ringing, rail, t, tell } = useLink()
  const start = useStartCall()
  useTone(ringing !== null && rail.own.presence !== 'dnd')
  if (ringing === null) return null
  const { name, title, room, video } = ringing
  const told = t(video ? 'call.ringsVideo' : 'call.rings').replace('{name}', name)
  return (
    <div className="ring" role="alert">
      <Face name={name} />
      <div className="ring-who">
        <b>{told}</b>
        {title === name ? null : <span className="quiet">{title}</span>}
      </div>
      <div className="ring-does">
        <button type="button" className="button strong" onClick={() => void start(room, !video)}><Icon name={video ? 'video' : 'phone'} /> {t('call.accept')}</button>
        <button type="button" className="button" onClick={() => tell('key', 'decline')}>{t('call.decline')}</button>
      </div>
    </div>
  )
}
