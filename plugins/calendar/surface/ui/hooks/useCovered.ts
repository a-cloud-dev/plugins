import { useEffect, useState } from 'react'

const COVERS = '[role="dialog"], [role="alertdialog"]'

export function useCovered(): boolean {
  const [isCovered, setCovered] = useState(false)
  useEffect(() => {
    const look = () => setCovered(document.querySelector(COVERS) !== null)
    const watcher = new MutationObserver(look)
    watcher.observe(document.body, { childList: true })
    look()
    return () => watcher.disconnect()
  }, [])
  return isCovered
}
