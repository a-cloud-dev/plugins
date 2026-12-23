const END = '%%EOF'
const TAIL = 2048

export function isWhole(bytes: Uint8Array): boolean {
  return new TextDecoder('latin1').decode(bytes.subarray(Math.max(0, bytes.length - TAIL))).includes(END)
}
