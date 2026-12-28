import { type FormEvent, type ReactNode, useEffect, useRef, useState } from 'react'
import { errorText } from '../api/client'
import { Button } from './buttons'

interface DialogProps {
  title: string
  onClose: () => void
  children?: ReactNode
  /** The buttons at the bottom right, Cancel first. */
  actions: ReactNode
  isWide?: boolean
  /** While something is being saved, the dialog can't be closed. */
  isBusy?: boolean
  onSubmit?: () => void
}

export function Dialog({ title, onClose, children, actions, isWide, isBusy, onSubmit }: DialogProps) {
  const dialog = useRef<HTMLDialogElement>(null)

  useEffect(() => {
    const element = dialog.current
    element?.showModal()
    return () => element?.close()
  }, [])

  const submit = (event: FormEvent) => {
    event.preventDefault()
    onSubmit?.()
  }
  return (
    <dialog
      ref={dialog}
      className={isWide ? 'dialog wide' : 'dialog'}
      aria-label={title}
      onCancel={(event) => {
        event.preventDefault()
        if (!isBusy) onClose()
      }}
    >
      <form onSubmit={submit}>
        <h2>{title}</h2>
        {children}
        <div className="dialog-actions">{actions}</div>
      </form>
    </dialog>
  )
}

interface ConfirmProps {
  title: string
  text: string
  action: string
  onConfirm: () => Promise<void>
  onClose: () => void
}

/** Asks before something is taken away. */
export function Confirm({ title, text, action, onConfirm, onClose }: ConfirmProps) {
  const { isBusy, problem, run } = useSaving()
  const confirm = () => run(onConfirm, onClose)
  return (
    <Dialog
      title={title}
      onClose={onClose}
      isBusy={isBusy}
      onSubmit={confirm}
      actions={
        <>
          <Button onClick={onClose} disabled={isBusy} autoFocus>
            Cancel
          </Button>
          <Button look="danger" type="submit" disabled={isBusy}>
            {action}
          </Button>
        </>
      }
    >
      <p>{text}</p>
      <Problem text={problem} />
    </Dialog>
  )
}

export function Problem({ text }: { text: string | null }) {
  if (!text) return null
  return (
    <p className="problem" role="alert">
      {text}
    </p>
  )
}

/** One change at a time, with what went wrong with the last one. */
export function useSaving() {
  const [isBusy, setIsBusy] = useState(false)
  const [problem, setProblem] = useState<string | null>(null)

  const run = async (change: () => Promise<unknown>, onDone?: () => void) => {
    if (isBusy) return
    setIsBusy(true)
    setProblem(null)
    try {
      await change()
      onDone?.()
    } catch (error) {
      setProblem(errorText(error))
    } finally {
      setIsBusy(false)
    }
  }
  return { isBusy, problem, setProblem, run }
}
