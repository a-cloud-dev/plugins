export function openMeetStream(code: string, onChange: () => void): () => void {
  const source = new EventSource(`/meet/${encodeURIComponent(code)}/events`)
  source.addEventListener('update', (event) => {
    if (event.data === '</stream>') source.close()
    else onChange()
  })
  return () => source.close()
}
