import type { ChatTranslator } from './messages'

export function typingText(names: readonly string[], t: ChatTranslator): string {
  const [first, second] = names
  if (first === undefined) return ''
  if (names.length === 1) return t('chat.typing.one', { name: first })
  if (names.length === 2 && second !== undefined) return t('chat.typing.two', { a: first, b: second })
  return t('chat.typing.many')
}
