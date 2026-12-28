/**
 * How the sign-in service's pages look: the same as the web page before sign-in. They can't
 * share its files, as their content policy allows no script and nothing but inline styles. So
 * keep this in step with `styles.css`, `styles/entry.css` and `controls/Logo.tsx` in apps/web.
 */

export const LOGO = `<svg class="logo" viewBox="32 16 193 224" fill="currentColor" aria-hidden="true">
<path d="M32 36A20 20 0 0 1 62.3 18.9L148.4 70.7A5 5 0 0 1 145.8 80L37 80A5 5 0 0 1 32 75Z"/>
<path d="M32 101A5 5 0 0 1 37 96L189 96A5 5 0 0 1 191.5 96.7L215 110.9A20 20 0 0 1 215 145.1L191.5 159.3A5 5 0 0 1 189 160L37 160A5 5 0 0 1 32 155Z"/>
<path d="M32 181A5 5 0 0 1 37 176L145.8 176A5 5 0 0 1 148.4 185.3L62.3 237.1A20 20 0 0 1 32 220Z"/>
</svg>`

export const STYLE = `
:root {
  color-scheme: dark;
  --ground: #191919;
  --ink: #f2f2f2;
  --ink2: #c2c2c2;
  --ink3: #a6a6a6;
  --on-ink: #141414;
  --up: rgb(255 255 255 / 6%);
  --up2: rgb(255 255 255 / 10%);
  --line: rgb(255 255 255 / 10%);
  --red: #ff8f84;
  --font: 'Segoe UI Variable Text', 'Segoe UI Variable', 'Segoe UI', Inter, system-ui, sans-serif;
  --display: 'Segoe UI Variable Display', 'Segoe UI Variable', 'Segoe UI', Inter, system-ui, sans-serif;
  --code: ui-monospace, 'Cascadia Mono', Consolas, Menlo, monospace;
}

@media (prefers-color-scheme: light) {
  :root {
    color-scheme: light;
    --ground: #f4f4f4;
    --ink: #1a1a1a;
    --ink2: #454545;
    --ink3: #5e5e5e;
    --on-ink: #ffffff;
    --up: rgb(0 0 0 / 4.5%);
    --up2: rgb(0 0 0 / 7.5%);
    --line: rgb(0 0 0 / 11%);
    --red: #b3261e;
  }
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--ground);
  color: var(--ink);
  font: 14px/20px var(--font);
}

:focus-visible {
  outline: 2px solid var(--ink);
  outline-offset: 2px;
}

main {
  display: grid;
  justify-items: start;
  gap: 16px;
  width: min(360px, calc(100vw - 32px));
  margin: 0 auto;
  padding: 16vh 0 48px;
}

.logo {
  height: 42px;
}

h1 {
  margin: 0;
  font: 600 26px/34px var(--display);
  overflow-wrap: anywhere;
}

p {
  margin: 0;
  color: var(--ink2);
  overflow-wrap: anywhere;
}

b {
  color: var(--ink);
  font-weight: 600;
}

.problem {
  color: var(--red);
}

form {
  display: grid;
  gap: 16px;
  width: 100%;
}

/* Forms of the sign-in library that hold nothing to see. Buttons outside them send them. */
form:not(:has(:not([type='hidden']))) {
  display: none;
}

label {
  display: grid;
  gap: 6px;
  color: var(--ink2);
  font-size: 12px;
  line-height: 17px;
}

input {
  width: 100%;
  height: 36px;
  padding: 0 10px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--up);
  color: var(--ink);
  font: 14px/20px var(--font);
}

input:focus-visible {
  outline-offset: -1px;
}

input::placeholder {
  color: var(--ink3);
}

.buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.button {
  display: inline-flex;
  align-items: center;
  height: 40px;
  padding: 0 18px;
  border: 0;
  border-radius: 6px;
  background: var(--up2);
  color: var(--ink);
  font: 500 14px/20px var(--font);
  text-decoration: none;
  cursor: pointer;
}

.button:hover {
  box-shadow: inset 0 0 0 1px var(--line);
}

.button.main {
  background: var(--ink);
  color: var(--on-ink);
  font-weight: 600;
}

.button.main:hover {
  box-shadow: none;
  opacity: 0.9;
}

.button.danger {
  color: var(--red);
}

.code,
input[name='user_code'] {
  font: 600 20px/28px var(--code);
  letter-spacing: 0.12em;
}

input[name='user_code'] {
  height: 48px;
  text-transform: uppercase;
}

input[name='user_code']::placeholder {
  font: 14px/20px var(--font);
  letter-spacing: normal;
  text-transform: none;
}

@media (max-width: 819px) {
  .button,
  input {
    height: 44px;
  }

  /* Phones zoom in on fields with smaller text. */
  input {
    font-size: 16px;
  }
}
`
