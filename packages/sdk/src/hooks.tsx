import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from 'react'
import {
  postDirty,
  postNavigate,
  postReady,
  postSaveBytes,
  postSaveText,
  postToast,
  rpcCall,
  subscribeHostMessages,
  type EditorInitPayload,
} from './protocol'

type PluginContextValue = {
  call: <T = unknown>(action: string, payload?: unknown) => Promise<T>
  toast: (message: string) => void
  navigate: (href: string) => void
  themeReady: boolean
}

const PluginContext = createContext<PluginContextValue | null>(null)

export function PluginProvider({ children }: { children: ReactNode }) {
  const [themeReady, setThemeReady] = useState(false)

  useEffect(() => {
    const unsub = subscribeHostMessages((msg) => {
      if (msg.type === 'acloud:theme') {
        setThemeReady(true)
      }
    })
    postReady()
    return unsub
  }, [])

  const call = useCallback(<T = unknown>(action: string, payload?: unknown) => {
    return rpcCall<T>(action, payload)
  }, [])

  return (
    <PluginContext.Provider
      value={{
        call,
        toast: postToast,
        navigate: postNavigate,
        themeReady,
      }}
    >
      {children}
    </PluginContext.Provider>
  )
}

export function usePlugin(): PluginContextValue {
  const ctx = useContext(PluginContext)
  if (!ctx) {
    throw new Error('usePlugin must be used inside <PluginProvider>')
  }
  return ctx
}

export type LoadedEditorFile = {
  project?: EditorInitPayload['project']
  name: string
  mime: string
  canEdit: boolean
  exportFormat?: EditorInitPayload['exportFormat']
  aiEnabled?: boolean
  serverTex?: boolean
  currentUser?: EditorInitPayload['currentUser']
  text: string
  bytes: Uint8Array
}

export function usePluginEditor(onInit?: (file: LoadedEditorFile) => void) {
  const plugin = usePlugin()
  const [file, setFile] = useState<LoadedEditorFile | null>(null)
  const [dirty, setDirtyState] = useState(false)
  const [saving, setSaving] = useState(false)
  const [protocolError, setProtocolError] = useState<string | null>(null)
  const saveHandlerRef = useRef<(() => void) | null>(null)
  const writable = useRef(false)
  const inFlight = useRef(false)
  const changedSinceSave = useRef(false)
  const onInitRef = useRef(onInit)

  useEffect(() => {
    onInitRef.current = onInit
  }, [onInit])

  const setDirty = useCallback((next: boolean) => {
    if (inFlight.current) changedSinceSave.current = next
    setDirtyState(next)
    postDirty(next)
  }, [])

  const registerSaveHandler = useCallback((handler: () => void) => {
    saveHandlerRef.current = handler
  }, [])

  const saveText = useCallback((text: string) => {
    if (!writable.current || inFlight.current) return
    inFlight.current = true
    changedSinceSave.current = false
    setSaving(true)
    postSaveText(text)
  }, [])

  const saveBytes = useCallback((bytes: Uint8Array) => {
    if (!writable.current || inFlight.current) return
    inFlight.current = true
    changedSinceSave.current = false
    setSaving(true)
    postSaveBytes(bytes)
  }, [])

  useEffect(() => {
    const handleInit = (payload: EditorInitPayload) => {
      const bytes = payload.bytes
        ? new Uint8Array(payload.bytes)
        : new TextEncoder().encode(payload.text ?? '')
      const text =
        payload.text !== undefined
          ? payload.text
          : new TextDecoder('utf-8', { fatal: false }).decode(bytes)
      const loaded: LoadedEditorFile = {
        name: payload.name,
        project: payload.project,
        mime: payload.mime,
        canEdit: payload.canEdit,
        exportFormat: payload.exportFormat,
        aiEnabled: payload.aiEnabled,
        serverTex: payload.serverTex,
        currentUser: payload.currentUser,
        text,
        bytes,
      }
      writable.current = loaded.canEdit
      inFlight.current = false
      changedSinceSave.current = false
      setFile(loaded)
      setDirtyState(false)
      setSaving(false)
      onInitRef.current?.(loaded)
    }

    const unsub = subscribeHostMessages((msg) => {
      if (msg.type === 'acloud:protocol-error') {
        writable.current = false
        inFlight.current = false
        setFile(null)
        setSaving(false)
        setProtocolError(msg.error)
      } else if (msg.type === 'acloud:init') {
        setProtocolError(null)
        handleInit(msg)
      } else if (msg.type === 'acloud:request-save') {
        saveHandlerRef.current?.()
      } else if (msg.type === 'acloud:saved' || msg.type === 'acloud:save-failed') {
        if (!inFlight.current) return
        inFlight.current = false
        setSaving(false)
        const unsaved = msg.type === 'acloud:save-failed' || changedSinceSave.current
        setDirtyState(unsaved)
        if (unsaved) postDirty(true)
      }
    })
    return unsub
  }, [])

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 's') {
        event.preventDefault()
        saveHandlerRef.current?.()
      }
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [])

  return {
    ...plugin,
    file,
    ready: file !== null,
    protocolError,
    dirty,
    saving,
    setDirty,
    saveText,
    saveBytes,
    registerSaveHandler,
  }
}
