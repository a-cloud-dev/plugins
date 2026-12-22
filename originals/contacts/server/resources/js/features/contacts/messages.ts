import { deContacts } from '@/i18n/de/contacts'
import { enContacts } from '@/i18n/en/contacts'
import { createFeatureTranslator, type FeatureTranslator } from '@/i18n/feature'

export type ContactsKey = keyof typeof enContacts
export type ContactsTranslator = FeatureTranslator<ContactsKey>

const { forLocale, useFeatureT } = createFeatureTranslator({ en: enContacts, de: deContacts })
export const contactsTranslator = forLocale
export const useContactsT = useFeatureT
