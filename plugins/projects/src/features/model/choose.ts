export function choose<T extends string>(list: readonly T[], value: string): T | undefined {
  return list.find((entry) => entry === value)
}
