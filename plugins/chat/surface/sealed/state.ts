import type { Arrival } from './arrivals.ts'
import type { Doubt } from './doubts.ts'
import type { Pairing, Standing } from './keys.ts'
import type { Partner } from './memory.ts'

export type State = { stage: 'opening' | 'broken' | 'stranger' | 'ready'; why: string; isSaved: boolean; pairing: Pairing | null; people: Standing[]; arrivals: Arrival[]; heard: number; device: string; doubt: Doubt | null; asked: string }
export type Hall = { me: string; room: string; people: Partner[] }
export type Event = Record<string, unknown> & { event_id: string }

export const START: State = { stage: 'opening', why: '', isSaved: true, pairing: null, people: [], arrivals: [], heard: 0, device: '', doubt: null, asked: '' }
export const LOST = new Set(['emptied', 'damaged'])
export const OVER = 'ended'
