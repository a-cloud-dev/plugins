import { Component, type ReactNode } from 'react'
import { useWords } from '../core/words.ts'

export function Stopped({ onAgain }: { onAgain: () => void }) {
  const say = useWords()
  return (
    <main className="stopped">
      <div role="alert">
        <p>{say(['This board could not be shown. The file is as it was saved last.', 'Dieses Board ließ sich nicht anzeigen. Die Datei ist so, wie sie zuletzt gespeichert wurde.'])}</p>
        <button type="button" className="ac-button ac-filled" onClick={onAgain}>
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
