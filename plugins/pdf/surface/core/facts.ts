const END = '%%EOF'
const TAIL = 2048

export function isWhole(bytes: Uint8Array): boolean {
  return new TextDecoder('latin1').decode(bytes.subarray(Math.max(0, bytes.length - TAIL))).includes(END)
}

const codesOf = (word: string) => [...word].map((letter) => letter.charCodeAt(0))
const SIGNED = codesOf('ByteRange')
const PROTECTED = codesOf('/Encrypt')

function holds(bytes: Uint8Array, [first = 0, ...rest]: readonly number[]): boolean {
  for (let at = bytes.indexOf(first); at >= 0; at = bytes.indexOf(first, at + 1)) {
    if (rest.every((code, step) => bytes[at + 1 + step] === code)) return true
  }
  return false
}

export const isSigned = (bytes: Uint8Array): boolean => holds(bytes, SIGNED)
export const isProtected = (bytes: Uint8Array): boolean => holds(bytes, PROTECTED)
