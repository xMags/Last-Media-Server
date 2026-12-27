import { useState } from 'react'
import { type Settings, api, errorText } from '../api'
import { listCountries } from '../countries'
import { Setting, useData } from '../ui'

const COUNTRIES = listCountries()

/** Whose charts and new music the music add-ons show: one choice for the whole server, saved as it is made. An app with a country of its own uses that. */
export function MusicCountrySetting() {
  const settings = useData(() => api<Settings>('/settings'))
  const [error, setError] = useState<string | null>(null)
  const [saving, setSaving] = useState(false)

  const save = async (musicCountry: string) => {
    setError(null)
    setSaving(true)
    try {
      await api('/settings', { method: 'PATCH', body: { musicCountry } })
    } catch (err) {
      setError(errorText(err))
    }
    await settings.reload()
    setSaving(false)
  }

  const problem = error ?? settings.error
  const hint = problem ? <span role="alert" style={{ color: 'var(--danger)' }}>{problem}</span> : 'Whose charts to show in apps without a country setting. The same for every music add-on.'
  return (
    <Setting label="Country" hint={hint} htmlFor="svc-country">
      <select id="svc-country" className="select" value={settings.data?.musicCountry ?? ''} disabled={saving || !settings.data} onChange={(e) => void save(e.target.value)}>
        <option value="">Worldwide</option>
        {COUNTRIES.map(({ code, name }) => <option key={code} value={code}>{name}</option>)}
      </select>
    </Setting>
  )
}
