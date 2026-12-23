import { useWords, type Words } from '../../core/words.ts'

const SETS: readonly (readonly [Words, string])[] = [
  [['Punctuation', 'Satzzeichen'], '– — … „ “ ” ‚ ‘ ’ « » · • § ¶ † ‡ ‰'],
  [['Currency and marks', 'Währung und Zeichen'], '€ £ ¥ ¢ © ® ™ ° № ª º ½ ⅓ ¼ ¾ ¹ ² ³'],
  [['Mathematics', 'Mathematik'], '± × ÷ ≠ ≈ ≤ ≥ ∞ √ ∑ ∏ ∫ ∂ ∆ ∈ ∩ ∪ ¬'],
  [['Arrows and ticks', 'Pfeile und Haken'], '← ↑ → ↓ ↔ ⇐ ⇒ ⇔ ✓ ✗ ★ ☆ ☐ ☑ ▪ ◦ ♥ ☎'],
  [['Greek', 'Griechisch'], 'α β γ δ ε ζ η θ λ μ π ρ σ τ φ χ ψ ω'],
]

export function SymbolGrid({ onChoose }: { onChoose: (char: string) => void }) {
  const say = useWords()
  return (
    <div className="symbols">
      {SETS.map(([words, chars]) => (
        <section key={words[0]} aria-label={say(words)}>
          <h4>{say(words)}</h4>
          <div>
            {chars.split(' ').map((char) => (
              <button key={char} type="button" role="menuitem" aria-label={char} onClick={() => onChoose(char)}>
                {char}
              </button>
            ))}
          </div>
        </section>
      ))}
    </div>
  )
}
