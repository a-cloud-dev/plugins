import type { FileView, MessageView } from '../generated.ts'
import { plainOf } from './plain.ts'

export type ChosenFile = { id: string; name: string; size: number }

type Say = (key: string) => string

export const nameOf = (file: FileView, t: Say): string => (file.hidden ? t('file.hidden') : file.name)

export const wordsOf = ({ text, file }: Pick<MessageView, 'text' | 'file'>, t: Say): string => plainOf(text) || (file ? nameOf(file, t) : '')

export const isPicture = ({ kind, file }: Pick<MessageView, 'kind' | 'file'>): boolean => kind === 'image' || file?.media_type.startsWith('image/') === true
