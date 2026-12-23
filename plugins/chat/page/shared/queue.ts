export function inTurn<Asked extends unknown[], Answer>(most: number, does: (...asked: Asked) => Promise<Answer>): (...asked: Asked) => Promise<Answer> {
  const waiting: (() => void)[] = []
  let running = 0
  const next = () => {
    if (running >= most) return
    const start = waiting.shift()
    if (!start) return
    running += 1
    start()
  }
  return (...asked) =>
    new Promise((resolve, reject) => {
      waiting.push(() => {
        const over = () => {
          running -= 1
          next()
        }
        does(...asked).then(resolve, reject).finally(over)
      })
      next()
    })
}
