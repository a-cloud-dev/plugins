export type Part = Map<string, Uint8Array>

function isPlaces(value: unknown): value is [string, number, number][] {
  return Array.isArray(value) && value.every((one) => Array.isArray(one) && typeof one[0] === 'string')
}

export function partOf(bytes: Uint8Array): Part {
  const size = new DataView(bytes.buffer, bytes.byteOffset).getUint32(0, true)
  const places: unknown = JSON.parse(new TextDecoder().decode(bytes.subarray(4, 4 + size)))
  if (!isPlaces(places)) throw new Error('a part without a list')
  const held = bytes.subarray(4 + size)
  return new Map(places.map(([path, from, to]) => [path, held.subarray(from, to)]))
}
