import { Field } from '../controls/fields'
import { LONGEST_PASSWORD, SHORTEST_PASSWORD } from '../library/limits'

interface NewPasswordProps {
  password: string
  again: string
  onPassword: (password: string) => void
  onAgain: (password: string) => void
  /** Leave out where the fields are simply called Password. */
  isChange?: boolean
  autoFocus?: boolean
}

/** A password typed twice, since nobody sees what they type. */
export function NewPassword({ password, again, onPassword, onAgain, isChange, autoFocus }: NewPasswordProps) {
  const label = isChange ? 'New password' : 'Password'
  return (
    <>
      <Field
        label={label}
        hint={`At least ${SHORTEST_PASSWORD} characters.`}
        type="password"
        autoComplete="new-password"
        maxLength={LONGEST_PASSWORD}
        autoFocus={autoFocus}
        value={password}
        onChange={(event) => onPassword(event.target.value)}
      />
      <Field
        label={`${label} again`}
        type="password"
        autoComplete="new-password"
        maxLength={LONGEST_PASSWORD}
        value={again}
        onChange={(event) => onAgain(event.target.value)}
      />
    </>
  )
}

export function passwordProblem(password: string, again: string): string | null {
  if (password.length < SHORTEST_PASSWORD) {
    return `Choose a password of at least ${SHORTEST_PASSWORD} characters.`
  }
  return password === again ? null : "The passwords don't match."
}
