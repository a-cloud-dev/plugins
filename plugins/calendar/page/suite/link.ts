import type { useCall } from '@a-cloud/ui'
import { connect } from '@/host/link'
import { gateOf } from '../pace.ts'
import { isAsk, relay, type Json, type Reply } from '../relay.ts'

type Call = ReturnType<typeof useCall>
type Heard = Parameters<Parameters<typeof connect>[0]['onMessage']>[0]

const CALLS_AT_MOST = 50
const CALLS_WITHIN_MS = 10_500

export function linkTo(call: Call, onUnsaved: (isUnsaved: boolean) => void): void {
  const enter = gateOf(CALLS_AT_MOST, CALLS_WITHIN_MS)
  let hear: Heard = () => undefined
  const answer = (data: Reply) => hear({ type: 'answer', data: data as Json })
  connect({
    onMessage: (listener) => {
      hear = listener
      return () => undefined
    },
    send: (type, data) => {
      if (type === 'ask' && isAsk(data)) void relay(call, data, enter).then(answer)
      if (type === 'unsaved' && typeof data === 'object' && data !== null && 'isUnsaved' in data) onUnsaved(data.isUnsaved === true)
    },
  })
}
