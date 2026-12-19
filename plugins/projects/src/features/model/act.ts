import { notifyError } from '@/ui/hooks/snackbar'
import { reload } from './nav'

export async function act<T>(run: () => Promise<T>, ...only: string[]): Promise<T | null> {
  try {
    const result = await run()
    reload(...only)
    return result
  } catch (cause) {
    notifyError(cause instanceof Error ? cause.message : String(cause))
    return null
  }
}

export async function attempt<T>(run: () => Promise<T>): Promise<T | null> {
  try {
    return await run()
  } catch (cause) {
    notifyError(cause instanceof Error ? cause.message : String(cause))
    return null
  }
}
