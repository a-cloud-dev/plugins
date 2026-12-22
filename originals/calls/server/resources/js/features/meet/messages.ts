import { deMeet } from '@/i18n/de/meet'
import { enMeet } from '@/i18n/en/meet'
import { createFeatureTranslator, type FeatureTranslator } from '@/i18n/feature'

export type MeetKey = keyof typeof enMeet
export type MeetTranslator = FeatureTranslator<MeetKey>

const { forLocale, useFeatureT } = createFeatureTranslator({ en: enMeet, de: deMeet })
export const meetTranslator = forLocale
export const useMeetT = useFeatureT
