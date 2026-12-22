import type { ChatKey, ChatTranslator } from '../messages'

const KEYS: Record<string, ChatKey> = {
  join: 'chat.state.join',
  leave: 'chat.state.leave',
  removed: 'chat.state.removed',
  invite: 'chat.state.invite',
  name: 'chat.state.name',
  topic: 'chat.state.topic',
}

export function stateText(body: string, who: string, t: ChatTranslator): string {
  const [code = '', ...rest] = body.split('|')
  const key = code === 'topic' && rest.join('|') === '' ? 'chat.state.topicCleared' : KEYS[code]
  if (key === undefined) return `${who} ${body}`
  const text = t(key, { name: rest.join('|') })
  return code === 'removed' ? text : `${who} ${text}`
}
