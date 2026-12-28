const SIGNS = /[.*+?^${}()|[\]\\]/g
const SHORT = /^[\p{Script=Latin}\p{N}]{1,3}$/u
const START = '(?<![\\p{L}\\p{M}\\p{N}])'

const RIGHT = /^[\p{Script=Arabic}\p{Script=Hebrew}\p{Script=Syriac}\p{Script=Thaana}\p{Script=Nko}]$/u

export const side = (text: string): 'rtl' | 'ltr' => (RIGHT.test(/\p{L}/u.exec(text)?.[0] ?? '') ? 'rtl' : 'ltr')

const wanted = (word: string) => `${SHORT.test(word) ? START : ''}${word.replace(SIGNS, '\\$&')}`

export function cut(text: string, words: string[]): string[] {
  if (words.length === 0) return [text]
  const longest = [...words].sort((a, b) => b.length - a.length)
  return text.split(new RegExp(`(${longest.map(wanted).join('|')})`, 'giu'))
}
