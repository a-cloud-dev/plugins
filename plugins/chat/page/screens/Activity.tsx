import type { Activity as Data } from '../generated.ts'
import { Desk } from './Talk.tsx'

export const Activity = ({ frame, notices }: Data) => <Desk frame={frame} area="chat" data={null} notices={notices} />
