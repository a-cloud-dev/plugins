import type { EventFields } from '../engine/model'
import { canOpen, piecesOf } from './links'

type MeetingFields = Pick<EventFields, 'location' | 'links' | 'description' | 'richDescription'>

const PLACES = /(?:^|\.)(?:meet\.google\.com|zoom\.us|teams\.microsoft\.com|teams\.live\.com|webex\.com|whereby\.com|jit\.si|gotomeeting\.com|meet\.goto\.com)$/
const OWN_SERVERS = /^(?:meet|meeting|call|conf|conference|video|jitsi|bbb)\d*\./
const ROOMS = /^\/(?:call|calls|meet)\/[^/]+/

function isMeeting(address: string): boolean {
  if (!canOpen(address) || !URL.canParse(address)) return false
  const { hostname, pathname } = new URL(address)
  return pathname.length > 1 && (PLACES.test(hostname) || OWN_SERVERS.test(hostname) || ROOMS.test(pathname))
}

export function meetingOf({ location, links, description, richDescription }: MeetingFields): string | null {
  const texts = [location, ...Object.values(links).map((link) => link.href), description, (richDescription ?? '').replaceAll('&amp;', '&')]
  const addresses = texts.flatMap((text) => piecesOf(text)).filter((piece) => piece.isLink)
  return addresses.find((piece) => isMeeting(piece.text))?.text ?? null
}
