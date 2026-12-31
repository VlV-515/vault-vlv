/** Goes through every screen of `npm run dev` and audits each one. Run it from the console. */
import { audit } from './audit.js';

const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const all = (selector) => [...document.querySelectorAll(selector)];
const press = async (selector, at = 0) => {
  const element = all(selector).at(at);
  if (!element) throw new Error(`missing ${selector}`);
  element.click();
  await pause(120);
};
const write = async (selector, value) => {
  const field = document.querySelector(selector);
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
  await pause(120);
};
const escape = async () => {
  all('dialog[open]').at(-1)?.dispatchEvent(new Event('cancel', { cancelable: true }));
  await pause(80);
};

export async function screens() {
  const found = {};
  let least = 99;
  const look = (name) => {
    const result = audit();
    least = Math.min(least, result.least);
    if (result.wrong.length) found[name] = result.wrong;
  };
  const row = (title) => all('.row').findIndex((one) => one.querySelector('.title')?.textContent === title);
  await pause(300);
  for (const title of all('.row .title').map((one) => one.textContent)) { await press('.row', row(title)); look(`item ${title}`); }
  await press('.row', row('Luna Mail'));
  await press('summary');
  await press('article .square[aria-label*=" "], article .square', 3);
  look('open history');
  await press('article header .square', 2); look('item menu'); await escape();
  await press('article header .square', 1); look('editor');
  await press('.make'); look('editor generator');
  await write('#title', 'Other'); await press('form header .square'); look('discard question');
  await press('.danger');
  await press('#new-item'); look('new menu'); await escape();
  await press('.bar .square', 1); look('choosing'); await press('.row'); await press('.row', 1); look('chosen'); await press('.bar .link');
  await press('.bar .square', 0); await escape();
  await write('#search', 'nothing like this'); look('no results'); await write('#search', '');
  await press('.tools .nav', -4); look('generator'); await press('.page .group button', 1); look('generator words');
  await press('.tools .nav', -3); look('report');
  await press('.tools .nav', -2);
  for (let i = 0; i < 6; i++) { await press('dialog nav button', i); look(`settings ${i}`); }
  await press('dialog nav button', 2); await press('dialog [role=switch]', 2); look('settings permission');
  await press('dialog nav button', 4); await press('dialog .body .plain'); look('update');
  await press('dialog nav button', 1); await press('dialog .body .plain'); look('master dialog'); await escape();
  await press('dialog nav button', 3); await press('dialog .plain', 0); look('restore'); await press('dialog .primary'); look('restore password');
  await write('#backup-secret', 'fictional one'); await press('dialog .primary'); look('restore info'); await escape();
  await press('dialog nav button', 3); await press('dialog .plain', 1); look('import'); await press('dialog .primary'); look('import found'); await press('dialog .primary'); look('imported'); await escape();
  await press('.scroll .nav');
  await press('.caption .square'); look('folder'); await escape();
  await press('.row', row('Río Bank')); await press('article header .square', 1); look('confirm'); await escape();
  await press('.tools .nav', -1); look('locked'); await press('form .link'); look('recovery'); await press('form .quiet'); look('start over'); await press('.danger'); look('welcome');
  await write('#master-new', 'fictional one'); await write('#master-again', 'fictional two'); await press('form .go'); look('welcome wrong');
  await write('#master-again', 'fictional one'); await press('form .go'); look('recovery key'); await press('section .primary'); look('empty vault');
  return { least, found };
}
