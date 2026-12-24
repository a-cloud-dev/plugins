import { useVisit } from '@a-cloud/ui'

export type Visit = ReturnType<typeof useVisit>
type Errors = Awaited<ReturnType<Visit>>

const PAUSES = [80, 160, 320, 640, 1280]

export async function patient(once: () => Promise<Errors>, rest: (pause: number) => Promise<void>): Promise<Errors> {
  let errors = await once()
  for (const pause of PAUSES) {
    if (errors.visit !== 'busy') return errors
    await rest(pause)
    errors = await once()
  }
  return errors
}

const rest = (pause: number) => new Promise<void>((done) => setTimeout(done, pause))
let line: Promise<unknown> = Promise.resolve()

export function useWrite(): Visit {
  const visit = useVisit()
  return (...order) => {
    const answer = line.then(() => patient(() => visit(...order), rest))
    line = answer.catch(() => undefined)
    return answer
  }
}
