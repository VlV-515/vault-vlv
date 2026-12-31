---
paths:
  - "src/**"
---

# Interface rules

- State and actions live in `lib/app.svelte.ts`. Only the dialogs with their own form and the quick
  panel call `api` on their own.
- Every visible text goes through `t()` and exists in English and Latin American Spanish.
- Colors come from the variables in `app.css`. The only loose ones are the flags.
- Icon-only buttons need `aria-label` and `title`.
- A new call to Rust also needs its fictional answer in `lib/demo.ts`.
- `tests/screens.js` measures contrast, overflow and covered buttons of every screen in the browser.
