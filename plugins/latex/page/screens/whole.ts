import type { useCall } from '@a-cloud/ui'
import { get } from '../generated.ts'
import { partIn } from './heard.ts'

type Call = ReturnType<typeof useCall>
type Address = Parameters<typeof get>[0]
type Whole = { errors: Record<string, string>; text: string }

export async function whole(call: Call, addressOf: (part: number) => Address, query: Record<string, string> = {}): Promise<Whole> {
  const parts: string[] = []
  for (let part = 0; ; part += 1) {
    const { errors, data } = await call('get', get(addressOf(part)), { ...query, part: String(part) })
    const { text, isLast } = partIn(data)
    parts.push(text)
    if (isLast || Object.keys(errors).length > 0) return { errors, text: parts.join('') }
  }
}
