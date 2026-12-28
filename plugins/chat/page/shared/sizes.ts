import { formatSize } from '@a-cloud/ui/size'

export const MOST_BYTES = 20 * 1024 * 1024

export const sizeOf = (bytes: number, locale: string): string => formatSize(bytes, locale).replace(/\s/g, '\u00a0')
