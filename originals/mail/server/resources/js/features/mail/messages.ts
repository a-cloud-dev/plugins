import { deMail } from '@/i18n/de/mail'
import { enMail } from '@/i18n/en/mail'
import { createFeatureTranslator, type FeatureTranslator } from '@/i18n/feature'

export type MailKey = keyof typeof enMail
export type MailTranslator = FeatureTranslator<MailKey>

const { forLocale, useFeatureT } = createFeatureTranslator({ en: enMail, de: deMail })
export const mailTranslator = forLocale
export const useMailT = useFeatureT
