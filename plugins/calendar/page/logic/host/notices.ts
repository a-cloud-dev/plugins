export type NoticeAction = { label: string; run: () => void }
export type NoticeOptions = { action?: NoticeAction; tone?: 'neutral' | 'error' }
type Say = (message: string, options?: NoticeOptions) => void

let say: Say = () => undefined

export function sayWith(next: Say): void {
  say = next
}

export const notify: Say = (message, options) => say(message, options)

export const notifyError = (message: string): void => say(message, { tone: 'error' })
