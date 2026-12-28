import type { Version } from './types.ts'

export const before = (versions: Version[], number: number): number | undefined => versions.find((one) => one.number < number)?.number

export function toVersion(id: number, versions: Version[], number: number, isCompared: boolean): string {
  const older = isCompared ? before(versions, number) : undefined
  return `/pages/${id}/history?${older === undefined ? `show=${number}` : `from=${older}&to=${number}`}`
}
