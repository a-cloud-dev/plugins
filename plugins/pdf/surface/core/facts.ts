const END = '%%EOF'
const TAIL = 2048

export function isWhole(bytes: Uint8Array): boolean {
  return new TextDecoder('latin1').decode(bytes.subarray(Math.max(0, bytes.length - TAIL))).includes(END)
}

const MARK = [...'ByteRange'].map((letter) => letter.charCodeAt(0))

export function isSigned(bytes: Uint8Array): boolean {
  const [first = 0, ...rest] = MARK
  for (let at = bytes.indexOf(first); at >= 0; at = bytes.indexOf(first, at + 1)) {
    if (rest.every((code, step) => bytes[at + 1 + step] === code)) return true
  }
  return false
}
