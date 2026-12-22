import type { CollabRoute } from '@/ui/editor/engine/session'

type Submitter = {
  submit: (command: string, params: unknown) => Promise<boolean>
  submitExclusive: (command: string, params: unknown, waiting: (by: string | null) => void) => Promise<boolean>
}

export function collabRoute(client: Submitter, waiting: (by: string | null) => void): CollabRoute {
  return {
    handles: (command) => command.replayable && command.collab !== 'local',
    run: (command, params) => (command.collab === 'exclusive' ? client.submitExclusive(command.id, params, waiting) : client.submit(command.id, params)),
  }
}
