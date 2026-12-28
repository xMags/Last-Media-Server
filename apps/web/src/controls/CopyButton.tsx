import { useEffect, useState } from 'react'
import { Button } from './buttons'

const COPIED_MS = 2000

interface CopyButtonProps {
  text: string
  /** What the text is, for screen readers. */
  of: string
}

export function CopyButton({ text, of }: CopyButtonProps) {
  const [result, setResult] = useState<string | null>(null)

  useEffect(() => {
    if (!result) return
    const reset = setTimeout(() => setResult(null), COPIED_MS)
    return () => clearTimeout(reset)
  }, [result])

  const copy = async () => setResult((await copyText(text)) ? 'Copied' : "Couldn't copy")
  const does = result ?? 'Copy'
  return (
    <Button onClick={copy} aria-label={`${does}: ${of}`} aria-live="polite">
      {does}
    </Button>
  )
}

/** An address or key to take elsewhere, with a button that copies it. */
export function CopyField({ label, text }: { label: string; text: string }) {
  return (
    <div className="copy-field">
      <input
        className="field code"
        readOnly
        value={text}
        aria-label={label}
        onFocus={(event) => event.target.select()}
      />
      <CopyButton text={text} of={label} />
    </div>
  )
}

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    return copyBySelection(text)
  }
}

/** Browsers offer no clipboard on plain http, which is how a server at home is reached. */
function copyBySelection(text: string): boolean {
  const field = document.createElement('textarea')
  field.value = text
  field.style.position = 'fixed'
  field.style.opacity = '0'
  // An open dialog makes everything outside it unreachable, also for selecting.
  const place = document.querySelector('dialog[open]') ?? document.body
  place.append(field)
  field.select()
  const isCopied = document.execCommand('copy')
  field.remove()
  return isCopied
}
