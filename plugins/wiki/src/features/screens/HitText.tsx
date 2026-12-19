export function HitText({ text }: { text: string }) {
  const pieces = text.split('\u0002')
  return (
    <p className="text-sm text-muted-foreground">
      {pieces.map((piece, index) => {
        const [plain, marked] = piece.split('\u0001')
        return (
          <span key={index}>
            {plain}
            {marked ? <mark className="rounded-sm bg-muted px-0.5 font-medium text-foreground">{marked}</mark> : null}
          </span>
        )
      })}
    </p>
  )
}
