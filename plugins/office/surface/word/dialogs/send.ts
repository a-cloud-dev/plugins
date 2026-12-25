import type { Model } from '../model.ts'
import type { Making } from '../../ui/sending.ts'

export { send, sendAll } from '../../ui/sending.ts'

export type Make = Making<Model>
