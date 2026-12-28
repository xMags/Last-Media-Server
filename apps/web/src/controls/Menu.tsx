import { type KeyboardEvent, useId, useLayoutEffect, useRef, useState } from 'react'
import type { Choice } from './fields'
import { CheckIcon, ChevronIcon } from './icons'

const GAP = 4
const EDGE = 8
/** Letters typed closer together than this belong to one word. */
const TYPING_MS = 700

interface MenuProps<T> {
  label: string
  choices: Array<Choice<T>>
  value: T
  onChange: (value: T) => void
  disabled?: boolean
  /** `field` has a border and fills its place, as in forms. */
  look?: 'plain' | 'field'
}

/** One of many choices, in a list that opens over the page. */
export function Menu<T>({ label, choices, value, onChange, disabled, look = 'plain' }: MenuProps<T>) {
  const id = useId()
  const button = useRef<HTMLButtonElement>(null)
  const list = useRef<HTMLDivElement>(null)
  const [isOpen, setIsOpen] = useState(false)
  const chosen = choices.findIndex((choice) => choice.value === value)
  const [marked, setMarked] = useState(chosen)
  const typed = useRef({ text: '', at: 0 })

  useLayoutEffect(() => {
    if (!isOpen || !list.current || !button.current) return
    placeUnder(list.current, button.current)
  }, [isOpen])

  useLayoutEffect(() => {
    if (isOpen) void list.current?.children[marked]?.scrollIntoView({ block: 'nearest' })
  }, [isOpen, marked])

  const open = () => {
    setMarked(Math.max(0, chosen))
    list.current?.showPopover()
    list.current?.focus()
  }
  const close = () => {
    list.current?.hidePopover()
    button.current?.focus()
  }
  const choose = (index: number) => {
    const choice = choices[index]
    close()
    if (choice && choice.value !== value) onChange(choice.value)
  }

  const markTyped = (letter: string) => {
    const now = Date.now()
    const isSameWord = now - typed.current.at < TYPING_MS
    const text = (isSameWord ? typed.current.text : '') + letter.toLowerCase()
    typed.current = { text, at: now }
    const found = choices.findIndex((choice) => choice.name.toLowerCase().startsWith(text))
    if (found >= 0) setMarked(found)
  }

  const onKeyDown = (event: KeyboardEvent) => {
    const last = choices.length - 1
    const moves: Record<string, () => void> = {
      ArrowDown: () => setMarked(Math.min(last, marked + 1)),
      ArrowUp: () => setMarked(Math.max(0, marked - 1)),
      Home: () => setMarked(0),
      End: () => setMarked(last),
      Enter: () => choose(marked),
      ' ': () => choose(marked),
      Escape: close,
      Tab: close,
    }
    const move = moves[event.key]
    if (move) move()
    else if (event.key.length === 1 && !event.ctrlKey && !event.metaKey) markTyped(event.key)
    else return
    event.preventDefault()
    event.stopPropagation()
  }

  return (
    <div className={`menu ${look}`}>
      <button
        ref={button}
        type="button"
        className="menu-button"
        aria-label={`${label}: ${choices[chosen]?.name ?? ''}`}
        aria-haspopup="listbox"
        aria-expanded={isOpen}
        disabled={disabled}
        onClick={open}
      >
        <span className="cut">{choices[chosen]?.name}</span>
        <ChevronIcon />
      </button>
      <div
        ref={list}
        className="menu-list"
        popover="auto"
        role="listbox"
        aria-label={label}
        aria-activedescendant={isOpen ? `${id}-${marked}` : undefined}
        tabIndex={-1}
        onToggle={(event) => setIsOpen(event.newState === 'open')}
        onKeyDown={onKeyDown}
      >
        {choices.map((choice, index) => (
          <div
            key={choice.name}
            id={`${id}-${index}`}
            className={index === marked ? 'menu-row marked' : 'menu-row'}
            role="option"
            aria-selected={index === chosen}
            onPointerMove={() => setMarked(index)}
            onClick={() => choose(index)}
          >
            <span className="cut">{choice.name}</span>
            {index === chosen && <CheckIcon size={14} />}
          </div>
        ))}
      </div>
    </div>
  )
}

/** Under the button, or above it when there is more room. Never past the window's edges. */
function placeUnder(list: HTMLElement, button: HTMLElement) {
  const at = button.getBoundingClientRect()
  const { innerWidth, innerHeight } = window
  const [below, above] = [innerHeight - at.bottom - GAP - EDGE, at.top - GAP - EDGE]
  list.style.minWidth = `${at.width}px`
  list.style.maxHeight = ''

  const isAbove = list.offsetHeight > below && above > below
  list.style.maxHeight = `${Math.min(isAbove ? above : below, 400)}px`
  const top = isAbove ? at.top - GAP - list.offsetHeight : at.bottom + GAP
  const left = Math.min(at.left, innerWidth - list.offsetWidth - EDGE)
  list.style.top = `${top}px`
  list.style.left = `${Math.max(EDGE, left)}px`
}
