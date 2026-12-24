import { FileWarning } from 'lucide-react'
import { Component, type ReactNode } from 'react'
import { useWords } from '../core/words.ts'

function Stopped({ onAgain }: { onAgain: () => void }) {
  const say = useWords()
  return (
    <main className="opening">
      <div role="alert">
        <FileWarning size={28} strokeWidth={1.5} aria-hidden />
        <p>{say(['Something in this file could not be shown. The file is as it was saved last.', 'Etwas in dieser Datei ließ sich nicht anzeigen. Die Datei ist so, wie sie zuletzt gespeichert wurde.'])}</p>
        <button type="button" className="filled" onClick={onAgain}>
          {say(['Open again', 'Neu öffnen'])}
        </button>
      </div>
    </main>
  )
}

export class Safe extends Component<{ children: ReactNode; onAgain: () => void }, { stopped: boolean }> {
  override state = { stopped: false }
  static getDerivedStateFromError = () => ({ stopped: true })
  override render(): ReactNode {
    return this.state.stopped ? <Stopped onAgain={this.props.onAgain} /> : this.props.children
  }
}
