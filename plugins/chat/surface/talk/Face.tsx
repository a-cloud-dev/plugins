import { avatarLook } from '@a-cloud/ui/surface'
import type { CSSProperties } from 'react'
import { Icon, type IconName } from './icons.tsx'

function lookOf(name: string): { style: CSSProperties; initials: string } {
  const { initials, background, color } = avatarLook(name.replace(/ \([^)]*\)$/, ''))
  return { style: { background, color }, initials }
}

export function Face({ name, small = false }: { name: string; small?: boolean }) {
  const { style, initials } = lookOf(name)
  return <span className={small ? 'face small' : 'face'} style={style} aria-hidden="true">{initials}</span>
}

const SIGNS: Record<string, IconName> = { group: 'people', meeting: 'calendar', channel: 'channel' }

export const RoomFace = ({ name, kind, presence }: { name: string; kind: string; presence?: string }) => {
  const sign = SIGNS[kind]
  if (presence !== undefined) return <span className="faced"><Face name={name} /><span className={`presence ${presence}`} /></span>
  return sign ? <span className="face sign" aria-hidden="true"><Icon name={sign} /></span> : <Face name={name} />
}

export const Heap = ({ names }: { names: string[] }) => <span className={`crowd of-${Math.min(names.length, 3)}`} aria-hidden="true">{names.slice(0, 3).map((name) => <Face key={name} name={name} small />)}</span>

export const Faces = ({ names }: { names: string[] }) => <span className="heap" aria-hidden="true">{names.slice(0, 3).map((name) => <Face key={name} name={name} small />)}</span>

export function TeamSign({ name }: { name: string }) {
  const { style, initials } = lookOf(name)
  return <span className="sign-box" style={style} aria-hidden="true">{initials}</span>
}
