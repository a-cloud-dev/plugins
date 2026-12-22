import { deChat } from '@/i18n/de/chat'
import { enChat } from '@/i18n/en/chat'
import { createFeatureTranslator, type FeatureTranslator } from '@/i18n/feature'

export type ChatKey = keyof typeof enChat
export type ChatTranslator = FeatureTranslator<ChatKey>

const { forLocale, useFeatureT } = createFeatureTranslator({ en: enChat, de: deChat })
export const chatTranslator = forLocale
export const useChatT = useFeatureT
