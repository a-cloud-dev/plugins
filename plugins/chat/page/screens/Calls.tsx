import type { Calls as Data } from '../generated.ts'
import { Desk } from './Talk.tsx'

export const Calls = ({ frame, calls }: Data) => <Desk frame={frame} area="chat" data={null} calls={calls} />
