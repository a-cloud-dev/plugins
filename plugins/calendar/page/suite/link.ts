import type { useCall } from '@a-cloud/ui'
import { answer, connect } from '@/host/link'
import { gateOf } from '../pace.ts'
import { isAsk, relay } from '../relay.ts'

type Call = ReturnType<typeof useCall>

const CALLS_AT_MOST = 50
const CALLS_WITHIN_MS = 10_500

export function linkTo(call: Call, onUnsaved: (isUnsaved: boolean) => void): void {
  const enter = gateOf(CALLS_AT_MOST, CALLS_WITHIN_MS)
  connect((type, data) => {
    if (type === 'ask' && isAsk(data)) void relay(call, data, enter).then(answer)
    if (type === 'unsaved' && 'isUnsaved' in data) onUnsaved(data.isUnsaved === true)
  })
}
