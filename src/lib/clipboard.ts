/** ⌘C on a selection goes through Rust too: hidden from clipboard managers, only on this Mac, and
 *  cleared later. */
import { api } from './api';

export function onCopy(event: ClipboardEvent) {
  const field = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement ? event.target : null;
  const text = field ? field.value.slice(field.selectionStart ?? 0, field.selectionEnd ?? 0) : String(getSelection());
  event.preventDefault();
  // What a password field hides is not copied, as in the rest of macOS.
  if (!text || field?.type === 'password') return;
  api.copyText(text).catch(() => {});
  // So that it can be undone.
  if (event.type === 'cut') document.execCommand('delete');
}
