import { useState } from 'react'
import { Check, CornerDownLeft, Send, Sparkles, Wand2 } from 'lucide-react'
import { Button, StatusChip, TextareaField } from '@acloud/plugin-sdk'
import type { LogIssue } from './logParser'

type Message = {
  role: 'user' | 'assistant'
  content: string
  code?: string
}

type Props = {
  activePath: string
  source: string
  issues: LogIssue[]
  canEdit: boolean
  call: <T = unknown>(action: string, payload?: unknown) => Promise<T>
  onInsertCode: (code: string) => void
  pendingPrompt?: string
  onClearPending?: () => void
}

function extractLatexBlock(reply: string): string | undefined {
  const match = reply.match(/```(?:latex|tex|bibtex)?\s*\n([\s\S]*?)```/i)
  return match?.[1]?.trim() || undefined
}

export function AiAssistPanel({ activePath, source, issues, canEdit, call, onInsertCode, pendingPrompt, onClearPending }: Props) {
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [insertedIdx, setInsertedIdx] = useState<number | null>(null)

  const sendPrompt = async (promptText: string) => {
    const trimmed = promptText.trim()
    if (!trimmed || busy) return
    setBusy(true)
    setError('')
    const excerpt = source.slice(0, 3500)
    const errSummary = issues.filter(i => i.severity === 'error').slice(0, 5).map(i => `${i.file}:${i.line ?? '?'} ${i.message}`).join('\n')
    const fullPrompt = [
      `Active LaTeX file: ${activePath}`,
      errSummary ? `Compile errors:\n${errSummary}` : '',
      `Current file content:\n\`\`\`latex\n${excerpt}\n\`\`\``,
      `Request: ${trimmed}`,
      'When providing LaTeX or BibTeX code to insert, wrap it in a ```latex``` code block.',
    ].filter(Boolean).join('\n\n')

    const nextHistory: Message[] = [...messages, { role: 'user', content: trimmed }]
    setMessages(nextHistory)
    setInput('')
    try {
      const res = await call<{ reply: string }>('tex:ai', {
        path: activePath,
        prompt: fullPrompt,
        messages: [
          ...messages.slice(-6).map(m => ({ role: m.role, content: m.content })),
          { role: 'user', content: fullPrompt },
        ],
      })
      const reply = res.reply || 'No response.'
      setMessages(prev => [...prev, { role: 'assistant', content: reply, code: extractLatexBlock(reply) }])
    } catch (err) {
      setError(err instanceof Error ? err.message : 'AI request failed.')
    } finally {
      setBusy(false)
    }
  }

  if (pendingPrompt && !busy) {
    onClearPending?.()
    void sendPrompt(pendingPrompt)
  }

  const firstError = issues.find(i => i.severity === 'error')

  return <div className="side-panel">
    <div className="panel-title">
      <Sparkles size={14} /> AI Assistant
      <div className="spacer" />
      <StatusChip tone="primary" label="LaTeX" />
    </div>

    <div className="ai-quick-actions">
      {firstError && (
        <Button variant="tonal" compact disabled={busy} onClick={() => void sendPrompt(`Fix the LaTeX error "${firstError.message}" near line ${firstError.line ?? 1} and return the corrected snippet.`)}>
          <Wand2 size={13} /> Fix compile error
        </Button>
      )}
      <Button variant="outlined" compact disabled={busy} onClick={() => void sendPrompt('Write a concise academic abstract summarizing this document in a \\begin{abstract}...\\end{abstract} block.')}>
        Write abstract
      </Button>
      <Button variant="outlined" compact disabled={busy} onClick={() => void sendPrompt('Generate a clean publication-ready booktabs table template matching this document topic.')}>
        Booktabs table
      </Button>
      <Button variant="outlined" compact disabled={busy} onClick={() => void sendPrompt('Improve the academic clarity and mathematical notation of the current section.')}>
        Polish prose
      </Button>
    </div>

    <div className="panel-list ai-thread">
      {messages.map((msg, idx) => (
        <div className={'ai-bubble ai-' + msg.role} key={idx}>
          <div className="ai-bubble-text">{msg.content}</div>
          {msg.code && canEdit && (
            <div className="pkg-actions">
              <Button
                variant="filled"
                compact
                onClick={() => {
                  onInsertCode(msg.code!)
                  setInsertedIdx(idx)
                }}
              >
                {insertedIdx === idx ? <><Check size={13} /> Inserted</> : <><CornerDownLeft size={13} /> Insert LaTeX</>}
              </Button>
            </div>
          )}
        </div>
      ))}
      {busy && <p className="panel-empty">Thinking…</p>}
      {error && <p role="alert" className="modal-error">{error}</p>}
      {!messages.length && !busy && <p className="panel-empty">Ask a.cloud AI to write equations, fix LaTeX errors, format tables, or generate BibTeX entries using your configured provider.</p>}
    </div>

    <div className="comment-composer">
      <TextareaField
        label="Ask AI about this document"
        value={input}
        onChange={e => setInput(e.target.value)}
        rows={2}
      />
      <Button variant="filled" compact disabled={busy || !input.trim()} onClick={() => void sendPrompt(input)}>
        <Send size={13} /> Send
      </Button>
    </div>
  </div>
}
