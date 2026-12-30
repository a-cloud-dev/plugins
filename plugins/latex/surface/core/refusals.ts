export const isBusy = (cause: unknown): boolean => cause instanceof Error && cause.message.includes('too many')

export const isFine = (cause: unknown): void => {
  if (!(cause instanceof Error && cause.message.includes('status 409'))) throw cause
}

export const wasRefused = (cause: unknown): boolean => cause instanceof Error && cause.message.includes('status 422')
