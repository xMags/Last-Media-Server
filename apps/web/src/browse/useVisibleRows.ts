import { type RefObject, useLayoutEffect, useState } from 'react'
import { type Plan, visibleRows } from '../library/plan'

/** Rows drawn above and below the visible ones, so that scrolling never shows a gap. */
const ROWS_AROUND = 3

/** The rows that are on screen, kept up to date while the page scrolls. */
export function useVisibleRows(plan: Plan, page: RefObject<HTMLElement | null>) {
  const [rows, setRows] = useState({ first: 0, end: 0 })

  useLayoutEffect(() => {
    const update = () => {
      const top = -(page.current?.getBoundingClientRect().top ?? 0)
      const next = visibleRows(plan, top, top + window.innerHeight, ROWS_AROUND)
      setRows((now) => (now.first === next.first && now.end === next.end ? now : next))
    }
    update()
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)
    return () => {
      window.removeEventListener('scroll', update)
      window.removeEventListener('resize', update)
    }
  }, [plan, page])

  return rows
}
