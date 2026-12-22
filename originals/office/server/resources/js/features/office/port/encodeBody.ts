export const COMPRESS_FROM_BYTES = 1024

export type EncodedBody = { data: string | Blob; headers: Record<string, string> }

export async function gzip(text: string): Promise<Blob> {
  const stream = new Blob([text]).stream().pipeThrough(new CompressionStream('gzip'))
  return new Response(stream).blob()
}

export async function encodeBody(value: unknown): Promise<EncodedBody> {
  const text = JSON.stringify(value)
  const plain: EncodedBody = { data: text, headers: { 'Content-Type': 'application/json' } }
  if (typeof CompressionStream === 'undefined' || text.length < COMPRESS_FROM_BYTES) return plain
  const packed = await gzip(text)
  if (packed.size >= text.length) return plain
  return { data: packed, headers: { 'Content-Type': 'application/json', 'Content-Encoding': 'gzip' } }
}
