import { useState } from 'react'
import { AlertCircle, AlertTriangle, CheckCircle2, FileText, Play, Sparkles, Terminal, X } from 'lucide-react'
import { Button, IconButton, RowButton, SegmentedControl, StatusChip } from '@acloud/plugin-sdk'
import type { LogIssue } from './logParser'

type Props = {
  log: string
  issues: LogIssue[]
  compiling: boolean
  aiEnabled?: boolean
  onJump: (file: string, line: number) => void
  onAskAi?: (issue: LogIssue) => void
  onCompile: () => void
  onClose: () => void
}

export function CompileLog({ log, issues, compiling, aiEnabled, onJump, onAskAi, onCompile, onClose }: Props) {
  const [tab, setTab] = useState<'issues' | 'raw'>('issues')
  const errors = issues.filter(item => item.severity === 'error')
  const warnings = issues.filter(item => item.severity === 'warning')

  return <div className="compile-log-panel">
    <div className="compile-log-header">
      <div className="compile-log-summary">
        {errors.length > 0 && <StatusChip tone="error" label={`${errors.length} ${errors.length === 1 ? 'error' : 'errors'}`} />}
        {warnings.length > 0 && <StatusChip tone="warning" label={`${warnings.length} ${warnings.length === 1 ? 'warning' : 'warnings'}`} />}
        {errors.length === 0 && warnings.length === 0 && log && <StatusChip tone="success" label="No issues" />}
      </div>
      <div className="spacer" />
      <SegmentedControl
        label="Log view"
        value={tab}
        items={[
          { id: 'issues', label: 'Logs & issues' },
          { id: 'raw', label: 'Raw output' },
        ]}
        onChange={setTab}
      />
      {aiEnabled && errors.length > 0 && onAskAi && (
        <Button variant="tonal" compact onClick={() => onAskAi(errors[0])}>
          <Sparkles size={13} /> Fix with AI
        </Button>
      )}
      <Button variant="outlined" compact disabled={compiling} onClick={onCompile}><Play size={13} /> Recompile</Button>
      <IconButton icon={X} label="Close compile log" onClick={onClose} />
    </div>

    {tab === 'issues' ? <div className="compile-log-body">
      {!log ? <div className="log-empty">
        <Terminal size={22} />
        <p>Compile your project to inspect errors, warnings, and TeX output.</p>
      </div> : issues.length === 0 ? <div className="log-empty log-ok">
        <CheckCircle2 size={22} />
        <p>Compiled cleanly with zero errors or warnings.</p>
      </div> : <div className="issue-list">
        {issues.map(issue => <RowButton
          key={issue.id}
          className={'issue-card issue-' + issue.severity}
          onClick={() => { if (issue.line) onJump(issue.file, issue.line) }}
        >
          <span className="issue-icon">
            {issue.severity === 'error' ? <AlertCircle size={15} /> : <AlertTriangle size={15} />}
          </span>
          <span className="issue-content">
            <span className="issue-head">
              <span className="issue-message">{issue.message}</span>
              <span className="issue-location">
                <FileText size={12} />
                {issue.file}{issue.line ? `:${issue.line}` : ''}
              </span>
            </span>
            {issue.detail && <span className="issue-detail">{issue.detail}</span>}
          </span>
        </RowButton>)}
      </div>}
    </div> : <div className="compile-log-body compile-log-raw">
      <pre>{log || 'Compile the document to see the raw TeX log.'}</pre>
    </div>}
  </div>
}
