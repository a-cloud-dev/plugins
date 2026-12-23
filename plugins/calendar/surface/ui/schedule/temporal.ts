import { Temporal as Polyfill } from 'temporal-polyfill'

export type TemporalNamespace = typeof Polyfill

export const Temporal: TemporalNamespace = Polyfill
