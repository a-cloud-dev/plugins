export type Loading = 'ready' | 'loading' | 'failed'

export function createLatest(tell: (state: Loading) => void): (work: () => Promise<void>) => Promise<void> {
  let newest = 0
  return async (work) => {
    newest += 1
    const mine = newest
    tell('loading')
    const end = await work().then((): Loading => 'ready', (): Loading => 'failed')
    if (mine === newest) tell(end)
  }
}
