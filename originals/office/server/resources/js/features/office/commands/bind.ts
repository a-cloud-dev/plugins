import type { BoundCommand, CommandDef, CommandHandlers, CommandState } from './types'

const nothing = () => undefined

export function bindCommands(defs: readonly CommandDef[], handlers: CommandHandlers, state: CommandState = {}): ReadonlyMap<string, BoundCommand> {
  const bound = new Map<string, BoundCommand>()
  for (const def of defs) {
    const run = handlers[def.id]
    bound.set(def.id, {
      id: def.id,
      label: def.label,
      icon: def.icon,
      shortcut: def.shortcut,
      alsoWith: def.alsoWith ?? [],
      visible: run !== undefined && !state.hidden?.has(def.id),
      enabled: run !== undefined && !state.disabled?.has(def.id) && !state.hidden?.has(def.id),
      active: state.active?.has(def.id) ?? false,
      run: run ?? nothing,
    })
  }
  return bound
}
