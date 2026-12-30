declare module '*.mjs' {
  import type { Glue } from './glue.ts'
  const glue: Glue
  export default glue
}
