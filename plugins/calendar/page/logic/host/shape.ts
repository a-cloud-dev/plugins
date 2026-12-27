export type Shape<T> = (value: unknown) => value is T

export const anything: Shape<unknown> = (_value): _value is unknown => true

export const words: Shape<string> = (value) => typeof value === 'string'

export const having =
  <T extends object>(...keys: (keyof T & string)[]): Shape<T> =>
  (value): value is T =>
    typeof value === 'object' && value !== null && keys.every((key) => key in value)

export const listOf =
  <T>(shape: Shape<T>): Shape<T[]> =>
  (value): value is T[] =>
    Array.isArray(value) && value.every(shape)
