const ARROW = ' → '

export type Pair = { first: string; second: string }

export function pairOf(option: string): Pair {
  const at = option.indexOf(ARROW)
  return at < 0 ? { first: option, second: '' } : { first: option.slice(0, at), second: option.slice(at + ARROW.length) }
}

export const joined = (first: string, second: string) => (second === '' ? first : `${first}${ARROW}${second}`)

export const firsts = (options: string[]) => [...new Set(options.map((option) => pairOf(option).first))]

export const seconds = (options: string[], first: string) => options.map(pairOf).filter((pair) => pair.first === first && pair.second !== '').map((pair) => pair.second)

export const summed = (options: string[]) =>
  firsts(options)
    .map((first) => ({ first, below: seconds(options, first).join(', ') }))
    .map(({ first, below }) => (below === '' ? first : `${first} (${below})`))
    .join(', ')

export function spelled(text: string): string {
  const parts = /^(.*?)\s*(?:→|->|>)\s*(.*)$/.exec(text.trim())
  return parts ? joined(parts[1]!.trim(), parts[2]!.trim()) : text.trim()
}

export type Option = { was: string | null; name: string; under: boolean }

export function openedOptions(options: string[], isPaired: boolean): Option[] {
  return options.map((option) => {
    const { first, second } = isPaired ? pairOf(option) : { first: option, second: '' }
    return { was: option, name: second || first, under: second !== '' }
  })
}

export function namesOf(options: Option[]): string[] {
  let first = ''
  return options.map(({ name, under }) => {
    if (under) return joined(first, name.trim())
    first = name.trim()
    return first
  })
}

function endOf(options: Option[], at: number): number {
  if (options[at]!.under) return at + 1
  const next = options.findIndex((option, index) => index > at && !option.under)
  return next < 0 ? options.length : next
}

export const without = (options: Option[], at: number): Option[] => [...options.slice(0, at), ...options.slice(endOf(options, at))]

export function raised(options: Option[], at: number): Option[] {
  const moved = options.slice(at, endOf(options, at))
  const rest = without(options, at)
  const before = options.slice(0, at).findLastIndex((option) => options[at]!.under || !option.under)
  return before < 0 ? options : [...rest.slice(0, before), ...moved, ...rest.slice(before)]
}

export function addedUnder(options: Option[], at: number): Option[] {
  const end = endOf(options, at)
  return [...options.slice(0, end), { was: null, name: '', under: true }, ...options.slice(end)]
}
