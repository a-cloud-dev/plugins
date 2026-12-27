const CALM_MS = 150

export function keeperOf(say: (isUnsaved: boolean) => void): () => () => void {
  let held = 0
  let isSaid = false
  let timer: ReturnType<typeof setTimeout> | undefined
  const calm = () => {
    isSaid = false
    say(false)
  }
  return () => {
    held += 1
    clearTimeout(timer)
    if (!isSaid) {
      isSaid = true
      say(true)
    }
    let isFree = false
    return () => {
      if (isFree) return
      isFree = true
      held -= 1
      if (held === 0) timer = setTimeout(calm, CALM_MS)
    }
  }
}
