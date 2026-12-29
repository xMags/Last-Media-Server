/** What a running tunnel reports. */
export interface TunnelListener {
  /** An error line of cloudflared's. It may go on trying by itself. */
  onProblem(line: string): void
  /** Whether it is connected, told again and again. */
  onReady(isReady: boolean): void
  /** The Windows app first needs the owner's word for this tunnel. It starts by itself then. */
  onNotAllowed(): void
  onEnded(code: number | null): void
  /** It can't run at all. */
  onFailed(isMissing: boolean): void
}

export interface TunnelRun {
  /** Resolves when it has ended. Nothing is reported any more from the call on. */
  stop(): Promise<void>
}

/** Runs cloudflared once for a token: beside this server, or outside its box in the Windows app. */
export interface TunnelProgram {
  start(token: string, listener: TunnelListener): TunnelRun
}
