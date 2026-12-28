import { useState } from 'react'
import { CopyButton } from '../../controls/CopyButton'
import { ChoiceBar } from '../../controls/fields'
import {
  type ProxyPlace,
  caddyFile,
  domainOf,
  nginxSite,
  proxyTarget,
  recordName,
} from '../../library/outside'
import { AddressField, CheckAddress, type GuideProps, MoreHelp, Step, Values } from './guide'

const PLACES: Array<{ value: ProxyPlace; name: string }> = [
  { value: 'docker', name: 'This computer, in Docker' },
  { value: 'host', name: 'This computer' },
  { value: 'other', name: 'Another computer' },
]

type Proxy = 'caddy' | 'nginx'

const PROXIES: Array<{ value: Proxy; name: string }> = [
  { value: 'caddy', name: 'Caddy' },
  { value: 'nginx', name: 'Nginx' },
]

export function ProxyGuide(props: GuideProps) {
  const { view, showsCheck, address, onAddress } = props
  const domain = domainOf(address)
  return (
    <ol className="steps">
      <Step title="Your domain">
        <div className="step-row">
          <AddressField label="Your domain" address={address} onAddress={onAddress} />
        </div>
      </Step>
      <Step title="Point it at your home">
        <p>Add this record where the DNS of your domain is managed:</p>
        <Values
          values={[
            ['Type', 'A'],
            ['Name', recordName(domain)],
            ['Value', 'The public IP address of your home'],
            ['Proxy', "DNS only, if it's on Cloudflare"],
          ]}
        />
        <MoreHelp>
          <li>To see your public IP address, search "what is my IP" on a device at home.</li>
          <li>
            If that address changes now and then, the record needs a dynamic DNS updater. A Cloudflare Tunnel
            avoids this.
          </li>
        </MoreHelp>
      </Step>
      <Step title="Open ports 80 and 443">
        <p>
          In the <b>Port forwarding</b> settings of your router, send TCP ports 80 and 443 to the computer that
          runs your proxy. Don't forward port {view.port}: the server should only be reached through the proxy.
        </p>
        <MoreHelp>
          <li>Port 80 lets the proxy get its HTTPS certificate. Apps use 443.</li>
          <li>
            The server believes what your proxy says about the address of each visitor. Reached directly from the
            internet, it couldn't tell a visitor from the proxy.
          </li>
          <li>
            If the internet address your router shows differs from your public IP address, your provider shares it
            between homes, and ports can't be opened. Use a Cloudflare Tunnel then.
          </li>
        </MoreHelp>
      </Step>
      <Step title="Add it to your proxy">
        <ProxyFile domain={domain} serverPort={view.port} />
      </Step>
      {showsCheck && (
        <Step title="Check your address">
          <CheckAddress {...props}>
            <span className={domain ? 'step-value' : 'step-value quiet'}>
              {domain || 'Enter your domain in the first step'}
            </span>
          </CheckAddress>
        </Step>
      )}
    </ol>
  )
}

function ProxyFile({ domain, serverPort }: { domain: string; serverPort: number }) {
  const [proxy, setProxy] = useState<Proxy>('caddy')
  const [place, setPlace] = useState<ProxyPlace>('docker')
  const target = proxyTarget(place, serverPort, window.location)
  const file = proxy === 'caddy' ? caddyFile(domain, target) : nginxSite(domain, target)
  return (
    <>
      <p>Where your proxy runs, and which one it is:</p>
      <div className="step-row">
        <ChoiceBar label="Where your proxy runs" choices={PLACES} value={place} onChange={setPlace} />
        <ChoiceBar label="Your proxy" choices={PROXIES} value={proxy} onChange={setProxy} />
      </div>
      <div className="snippet">
        <pre className="code">{file}</pre>
        <CopyButton text={file} of="Configuration" />
      </div>
      {proxy === 'caddy' ? (
        <p>Add it to your Caddyfile and reload Caddy. It gets the HTTPS certificate by itself.</p>
      ) : (
        <p>
          Add it as a site and reload Nginx. For HTTPS, run{' '}
          <span className="code">certbot --nginx -d {domain || 'media.example.com'}</span>
        </p>
      )}
      <MoreHelp>
        {proxy === 'caddy' && (
          <li>
            Caddy in Docker reloads with{' '}
            <span className="code">
              docker exec &lt;container&gt; caddy reload --config /etc/caddy/Caddyfile
            </span>
          </li>
        )}
        {place === 'docker' && (
          <li>
            If the proxy can't find host.docker.internal, which is usual on Linux, add{' '}
            <span className="code">extra_hosts: ["host.docker.internal:host-gateway"]</span> to its compose service
            and create it again.
          </li>
        )}
        {place === 'other' && (
          <li>
            &lt;this computer's address&gt; stands for the address of this computer in your home network, for
            example 192.168.1.20.
          </li>
        )}
        <li>A new DNS record can take a few minutes to be seen everywhere.</li>
      </MoreHelp>
    </>
  )
}
