import { Icon, type IconName } from './icons.tsx'

const HUES = ['indigo', 'blue', 'teal', 'green', 'violet', 'pink', 'orange', 'red']

const hueOf = (name: string): string => {
  let hash = 0
  for (const char of name) hash = (hash * 31 + (char.codePointAt(0) ?? 0)) >>> 0
  return HUES[hash % HUES.length] ?? 'indigo'
}

const initials = (name: string): string => {
  const words = name.trim().split(/\s+/).filter(Boolean)
  return `${words[0]?.[0] ?? '?'}${words.length > 1 ? (words.at(-1)?.[0] ?? '') : ''}`.toUpperCase()
}

export const Face = ({ name, small = false }: { name: string; small?: boolean }) => <span className={`face ${hueOf(name)}${small ? ' small' : ''}`} aria-hidden="true">{initials(name)}</span>

const SIGNS: Record<string, IconName> = { group: 'people', meeting: 'calendar', channel: 'channel' }

export const RoomFace = ({ name, kind }: { name: string; kind: string }) => {
  const sign = SIGNS[kind]
  return sign ? <span className="face sign" aria-hidden="true"><Icon name={sign} /></span> : <Face name={name} />
}

export const Faces = ({ names }: { names: string[] }) => <span className="heap" aria-hidden="true">{names.slice(0, 3).map((name) => <Face key={name} name={name} small />)}</span>

export const TeamSign = ({ name }: { name: string }) => <span className={`sign-box ${hueOf(name)}`} aria-hidden="true">{initials(name)}</span>
