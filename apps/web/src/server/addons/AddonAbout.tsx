import type { ReactNode } from 'react'
import type { LinkedService } from '../../api/types'
import { Section } from '../../controls/panels'
import { cataloguesByType, offersOf, takesKey, typeName } from '../../library/addons'
import { when } from '../../library/dates'
import { joined } from '../../library/words'

/** What an add-on says about itself, and how it is doing. */
export function AddonAbout({ addon, actions }: { addon: LinkedService; actions: ReactNode }) {
  const facts = addon.addon
  const catalogues = cataloguesByType(addon)
  return (
    <Section title="About" actions={actions}>
      <dl className="box facts">
        <Fact name="Description">{facts?.description}</Fact>
        <Fact name="For">{joined(facts?.types.map(typeName) ?? [])}</Fact>
        <Fact name="Offers">{joined(offersOf(addon))}</Fact>
        <Fact name="Catalogues">
          {catalogues.length > 0 &&
            catalogues.map(({ type, names }) => (
              <div key={type}>
                <span className="quiet">{type}</span> {joined(names)}
              </div>
            ))}
        </Fact>
        {takesKey(addon) && <Fact name="Key">{addon.hasToken ? 'Saved, and never shown to apps' : 'None'}</Fact>}
        <Fact name="Last answered">
          {addon.lastError ? (
            <span className="problem">{addon.lastError}</span>
          ) : (
            when(addon.lastCheckAt)
          )}
        </Fact>
      </dl>
    </Section>
  )
}

/** Left out when there is nothing to say. */
function Fact({ name, children }: { name: string; children: ReactNode }) {
  if (!children) return null
  return (
    <div>
      <dt>{name}</dt>
      <dd>{children}</dd>
    </div>
  )
}
