let counter = 0

export function newId(): string {
  counter += 1
  return `n${Date.now().toString(36)}${counter}`
}
