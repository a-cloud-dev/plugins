const texts = new Map<string, { room: string; text: string }>()

export const startedText = (message: string): string | undefined => texts.get(message)?.text

export const startedIn = (room: string): string | null => [...texts].findLast(([, one]) => one.room === room)?.[0] ?? null

export const keepStarted = (message: string, room: string, text: string): void => {
  texts.delete(message)
  texts.set(message, { room, text })
}

export const dropStarted = (message: string): void => void texts.delete(message)
