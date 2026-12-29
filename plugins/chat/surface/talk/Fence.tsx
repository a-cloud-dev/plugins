import { Component, type ReactNode } from 'react'

type Props = { children: ReactNode; instead: ReactNode }

export class Fence extends Component<Props, { isBroken: boolean }> {
  state = { isBroken: false }

  static getDerivedStateFromError() {
    return { isBroken: true }
  }

  render() {
    return this.state.isBroken ? this.props.instead : this.props.children
  }
}
