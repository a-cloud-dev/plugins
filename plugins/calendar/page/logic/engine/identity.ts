export function isMe(addresses: readonly string[], address: string): boolean {
  const wanted = address.trim().toLowerCase()
  return wanted !== '' && addresses.some((own) => own.trim().toLowerCase() === wanted)
}
