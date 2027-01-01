const PAGE = 65_536
const FIRST = 1024
const MOSTS = [32_768, 16_384, 8192]
const STEP = PAGE / Int32Array.BYTES_PER_ELEMENT

function emptied(memory: WebAssembly.Memory): void {
  const words = new Int32Array(memory.buffer)
  for (let at = 0; at < words.length; at += STEP) {
    const page = words.subarray(at, at + STEP)
    if (page.some((word) => word !== 0)) page.fill(0)
  }
}

export const SHORT = 'memory'

export const isShort = (words: string): boolean => /memory exhausted|out of memory|\bOOM\b|enlarge memory|could not allocate/i.test(words)

function made(): WebAssembly.Memory {
  for (const maximum of MOSTS) {
    try {
      return new WebAssembly.Memory({ initial: FIRST, maximum })
    } catch {
      continue
    }
  }
  throw new Error(SHORT)
}

export function lending(): () => WebAssembly.Memory {
  let held: WebAssembly.Memory | undefined
  return () => {
    if (held) emptied(held)
    held ??= made()
    return held
  }
}
