import type { IconName } from '@a-cloud/ui/surface'

const ENDINGS: readonly [IconName, RegExp][] = [
  ['pdf', /\.pdf$/i],
  ['spreadsheet', /\.(xlsx?|ods|csv|tsv|numbers)$/i],
  ['presentation', /\.(pptx?|odp|key)$/i],
  ['document', /\.(docx?|odt|rtf|txt|md|pages)$/i],
  ['package', /\.(zip|gz|tar|7z|rar)$/i],
]

export function signOf(type: string, name: string): IconName {
  if (type.startsWith('image/')) return 'picture'
  if (type.startsWith('video/') || type.startsWith('audio/')) return 'media'
  return ENDINGS.find(([, ending]) => ending.test(name))?.[0] ?? (type === 'application/pdf' ? 'pdf' : 'file')
}
