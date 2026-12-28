import { type FormEvent, type ReactNode, useRef, useState } from 'react'
import { usePage } from '../app/page'
import { useBack } from '../app/useBack'
import { BackLink, Button, TextLink } from '../controls/buttons'
import { Problem, useSaving } from '../controls/Dialog'
import { Field } from '../controls/fields'
import { type FileToName, episodeNumber } from '../library/naming'
import { joined, size } from '../library/words'
import { say } from '../state/message'
import { useIsAway } from '../state/session'
import { ignoreFile, nameFile } from '../state/unnamed'
import { Candidates } from './Candidates'
import { useCandidates } from './useCandidates'

const EPISODE_ADVICE = 'Enter the season and episode as numbers. Specials are season 0.'

interface NamingFormProps {
  file: FileToName
  /** The line above the name of the file. */
  above: string
  parent: string
  parentName: string
  /** A file that waits for a name can also be ignored or skipped. A wrong title is just left. */
  isWaiting: boolean
  onDone: () => void
}

/** Asks which title a file is. */
export function NamingForm({ file, above, parent, parentName, isWaiting, onDone }: NamingFormProps) {
  usePage('Name a file')
  const back = useBack(parent, parentName)
  const naming = useNaming(file, onDone)
  const { knownTitle } = file
  const asksEpisodeOnly = knownTitle !== null && !naming.isOtherShow

  const others = isWaiting && (
    <div className="naming-others">
      <Button onClick={naming.ignore} disabled={naming.isLocked}>
        Ignore this file
      </Button>
      <Button onClick={onDone} disabled={naming.isBusy}>
        Skip for now
      </Button>
    </div>
  )
  return (
    <div className="naming">
      <BackLink to={back.to} onClick={back.go} />
      <div className="naming-column">
        <p className="quiet">{above}</p>
        <h1>{file.name}</h1>
        <p className="path">{joined([file.folder, size(file.sizeBytes)])}</p>
        {asksEpisodeOnly ? (
          <form onSubmit={(event) => naming.submit(event, knownTitle)}>
            <h2>Which episode of {knownTitle.name} is it?</h2>
            <div className="naming-fields">
              <NumberFields naming={naming} />
              <Button look="main" type="submit" disabled={naming.isLocked}>
                Save
              </Button>
              {others}
            </div>
            <Problem text={naming.problem} />
            <TextLink className="other-show" onClick={naming.chooseOtherShow}>
              It's another show
            </TextLink>
          </form>
        ) : (
          <TitleQuestion file={file} naming={naming} others={others} />
        )}
      </div>
    </div>
  )
}

type Naming = ReturnType<typeof useNaming>

interface TitleQuestionProps {
  file: FileToName
  naming: Naming
  others: ReactNode
}

function TitleQuestion({ file, naming, others }: TitleQuestionProps) {
  const [typed, setTyped] = useState('')
  const { results, retry } = useCandidates(file, typed)
  const id = results.kind === 'id' ? { imdbId: results.id, name: null } : null
  return (
    <form onSubmit={(event) => naming.submit(event, id)}>
      <h2>Which one is it?</h2>
      <Candidates results={results} isLocked={naming.isLocked} onChoose={naming.choose} onRetry={retry} />
      <div className="naming-fields">
        <Field
          className="title-field"
          label="Another title, or an IMDb ID"
          value={typed}
          onChange={(event) => setTyped(event.target.value)}
        />
        {file.kind === 'show' && <NumberFields naming={naming} />}
        {others}
      </div>
      <Problem text={naming.problem} />
    </form>
  )
}

function NumberFields({ naming }: { naming: Naming }) {
  return (
    <>
      <Field
        ref={naming.seasonField}
        className="number-field"
        label="Season"
        inputMode="numeric"
        value={naming.season}
        onChange={(event) => naming.setSeason(event.target.value)}
      />
      <Field
        ref={naming.episodeField}
        className="number-field"
        label="Episode"
        inputMode="numeric"
        value={naming.episode}
        onChange={(event) => naming.setEpisode(event.target.value)}
      />
    </>
  )
}

export interface ChosenTitle {
  imdbId: string
  /** Null when only the ID was typed. */
  name: string | null
}

/** What is typed about the episode, and giving the file its name. */
function useNaming(file: FileToName, onDone: () => void) {
  const { isBusy, problem, setProblem, run } = useSaving()
  const isAway = useIsAway()
  const [season, setSeason] = useState(file.season?.toString() ?? '')
  const [episode, setEpisode] = useState(file.episode?.toString() ?? '')
  const [isOtherShow, setIsOtherShow] = useState(false)
  const seasonField = useRef<HTMLInputElement>(null)
  const episodeField = useRef<HTMLInputElement>(null)
  const isLocked = isBusy || isAway

  const finish = (message: string) => () => {
    say(message)
    onDone()
  }
  const choose = ({ imdbId, name }: ChosenTitle) => {
    if (isLocked) return
    const said = name ? `Named ${name}` : 'Saved'
    if (file.kind === 'movie') return void run(() => nameFile(file.id, { imdbId }), finish(said))

    const numbers = episodeNumber(season, episode)
    if (!numbers) {
      setProblem(EPISODE_ADVICE)
      const missing = season.trim() ? episodeField : seasonField
      return missing.current?.focus()
    }
    void run(() => nameFile(file.id, { imdbId, ...numbers }), finish(said))
  }

  return {
    season,
    setSeason,
    episode,
    setEpisode,
    seasonField,
    episodeField,
    isOtherShow,
    chooseOtherShow: () => setIsOtherShow(true),
    isBusy,
    /** Nothing can be changed while a change is under way or the server is away. */
    isLocked,
    problem,
    choose,
    submit: (event: FormEvent, title: ChosenTitle | null) => {
      event.preventDefault()
      if (title) choose(title)
    },
    ignore: () => void run(() => ignoreFile(file.id), finish('Left out of the library')),
  }
}
