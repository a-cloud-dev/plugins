const FIRST_MS = 2_000
const MOST_MS = 30_000

const rest = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms))

export async function patiently(work: () => Promise<void>, isGone: () => boolean, rests = rest): Promise<void> {
  for (let wait = FIRST_MS; !isGone(); wait = Math.min(wait * 2, MOST_MS)) {
    const isDone = await work().then(() => true, () => false)
    if (isDone) return
    await rests(wait)
  }
}
