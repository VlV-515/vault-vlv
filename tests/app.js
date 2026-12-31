// Runs inside the window of the real app. `scripts/test-app.mjs` starts it and reads what it reports.
// PART is written before this text.
(async () => {
  const { invoke } = window.__TAURI_INTERNALS__;
  const { audit } = await import('/tests/audit.js');
  const report = (text, last = false) => invoke('test_report', { text, last });
  const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const all = (selector) => [...document.querySelectorAll(selector)];
  const top = () => all('dialog[open]').at(-1) ?? document;
  async function until(what, test, limit = 3000) {
    for (const end = Date.now() + limit; Date.now() < end; await pause(30)) {
      const value = await test();
      if (value) return value;
    }
    throw new Error(`waited for: ${what}\n${(all('dialog[open]').at(-1) ?? document.body).innerText.slice(0, 500)}`);
  }
  async function check(name, run) {
    try {
      await run();
      await report(`✓ ${name}`);
    } catch (error) {
      await report(`✗ ${name}\n    ${error?.message ?? JSON.stringify(error)}`);
    }
  }
  const equal = (got, wanted) => {
    if (JSON.stringify(got) !== JSON.stringify(wanted)) throw new Error(`got ${JSON.stringify(got)}, wanted ${JSON.stringify(wanted)}`);
  };
  const refuses = async (code, work) => {
    const error = await work().then(() => ({ code: 'nothing' }), (failure) => failure);
    equal(error.code, code);
  };
  /** Clicks what is really at that point, so anything on top makes it fail. */
  async function click(target) {
    const element = typeof target === 'string' ? await until(target, () => named(target)) : target;
    element.scrollIntoView({ block: 'nearest' });
    const { left, top: y, width, height } = element.getBoundingClientRect();
    const [clientX, clientY] = [left + width / 2, y + height / 2];
    const hit = document.elementFromPoint(clientX, clientY);
    if (!element.contains(hit)) throw new Error(`something covers ${element.outerHTML.slice(0, 120)}: ${hit?.outerHTML.slice(0, 120)}`);
    for (const type of ['pointerdown', 'mousedown', 'mouseup', 'click']) hit.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, clientX, clientY }));
    await pause(70);
  }
  /** A button by its name, the ones of an open dialog first. */
  const named = (name) => [...top().querySelectorAll('button')].find((one) => one.offsetParent !== null && !one.disabled && (one.getAttribute('aria-label') ?? one.querySelector('.title, .cut')?.textContent ?? one.textContent).trim() === name);
  const fill = async (selector, value) => {
    const field = await until(selector, () => top().querySelector(selector));
    field.value = value;
    field.dispatchEvent(new Event(field.matches('select') ? 'change' : 'input', { bubbles: true }));
    await pause(40);
  };
  const titles = () => all('.row .title').map((one) => one.textContent);
  const open = async (title) => {
    await click(await until(title, () => all('.row').find((one) => one.querySelector('.title').textContent === title)));
    await until(`${title} open`, () => document.querySelector('#item-title')?.textContent === title);
  };
  const line = (label) => all('.line').find((one) => one.querySelector('small')?.textContent === label);
  const value = (label) => line(label)?.querySelector('.value > span')?.textContent;
  const says = (text) => until(text, () => (all('dialog[open]').at(-1) ?? document.body).innerText.includes(text));
  const gone = () => until('no dialog', () => !document.querySelector('dialog[open]'));
  const clean = (where) => {
    const { wrong } = audit();
    if (wrong.length) throw new Error(`${where}: ${wrong.join(' | ')}`);
  };
  const menu = (event) => invoke('plugin:event|emit', { event: 'menu', payload: event });
  const board = async () => (await invoke('test_clipboard'))[0];
  const stored = async (title) => (await invoke('view', { place: { kind: 'all' }, search: '' })).rows.find((row) => row.title === title);
  const enter = async (password) => {
    await until('the lock', () => document.querySelector('#secret'));
    await fill('#secret', password);
    await click('Unlock');
  };
  const MASTER = 'fictional vault';
  const NEXT = 'fictional second one';

  if (PART === 1) {
    await check('it starts locked, and only the master password opens it', async () => {
      await until('the lock', () => document.querySelector('#secret'));
      clean('lock');
      const now = await invoke('settings');
      await refuses('locked', () => invoke('save_settings', { settings: { ...now, lock_after: 0 } }));
      await refuses('locked', () => invoke('save_settings', { settings: { ...now, clear_after: 0 } }));
      await refuses('locked', () => invoke('view', { place: { kind: 'all' }, search: '' }));
      await enter('fictional wrong');
      await says('That is not the master password.');
      await enter(MASTER);
      await until('the list', () => titles().length === 15);
      clean('list');
    });
    await check('a hidden value shows, hides and gets copied as concealed', async () => {
      await open('Luna Mail');
      if (document.body.innerText.includes('Marea')) throw new Error('it was in sight');
      await click('Show Password');
      equal(value('Password'), 'Marea-Cobre-71-Nogal');
      await click('Hide Password');
      equal(value('Password'), '••••••••••');
      await click('Copy Password');
      await until('the clipboard', async () => (await board()) === 'Marea-Cobre-71-Nogal');
      const [, types] = await invoke('test_clipboard');
      if (!types.includes('org.nspasteboard.ConcealedType')) throw new Error(types.join());
      // ⌘C on a selection is hidden and cleared too.
      const notes = [...document.querySelectorAll('article .can-select')].find((one) => one.textContent.includes('backup address'));
      getSelection().selectAllChildren(notes);
      // A script cannot press ⌘C, but it can say that it was pressed.
      if (notes.dispatchEvent(new ClipboardEvent('copy', { bubbles: true, cancelable: true }))) throw new Error('macOS would copy it in its way');
      await until('the notes', async () => (await board())?.includes('backup address'));
      if (!(await invoke('test_clipboard'))[1].includes('org.nspasteboard.ConcealedType')) throw new Error('not concealed');
      getSelection().removeAllRanges();
      await click(line('User').querySelector('.value'));
      await until('the user', async () => (await board()) === 'ana@example.com');
    });
    await check('every item opens and looks right', async () => {
      for (const title of titles()) { await open(title); clean(title); }
    });
    await check('a guarded item asks for the master password, also below the interface', async () => {
      const { id } = await stored('Río Bank');
      const { fields } = await invoke('show_item', { id });
      await refuses('confirm', () => invoke('secret', { id, part: { kind: 'field', id: fields[1].id } }));
      await refuses('confirm', () => invoke('copy', { id, part: { kind: 'field', id: fields[1].id } }));
      await refuses('confirm', () => invoke('edit_item', { id }));
      await open('Río Bank');
      await click('Show Password');
      await fill('#confirm', 'fictional wrong');
      await click('Continue');
      await says('That is not the master password.');
      await fill('#confirm', MASTER);
      await click('Continue');
      await until('the password', () => value('Password') === 'vT9#kLm2!qRz4w');
    });
    await check('editing keeps the previous password', async () => {
      await open('Faro Energy');
      await click('Edit');
      clean('editor');
      await click('Generate a password');
      await until('a password', () => document.querySelector('output').textContent.length === 20);
      clean('generator in the editor');
      const made = document.querySelector('output').textContent;
      await click('Use this one');
      await click('Save');
      await until('the item', () => document.querySelector('#item-title'));
      await click('Show Password');
      equal(value('Password'), made);
      await click(document.querySelector('summary'));
      await click(document.querySelectorAll('details .square')[0]);
      await until('the old one', () => document.querySelector('details .value > span').textContent === 'faro123');
    });
    await check('a new item with a field of its own', async () => {
      await click('New');
      await click('Server');
      await click('Save');
      await says('Write a title');
      await fill('#title', 'Night server');
      await click('Add a field');
      await click('Hidden');
      const own = await until('the field', () => document.querySelector('[id^=label-]'));
      await fill(`#${own.id}`, 'Panel key');
      await fill(`#${own.id.replace('label', 'field')}`, 'DEMO-KEY');
      await click('Save');
      await until('the item', () => document.querySelector('#item-title')?.textContent === 'Night server');
      await click('Show Panel key');
      equal(value('Panel key'), 'DEMO-KEY');
    });
    await check('leaving without saving asks first', async () => {
      await click('Edit');
      await fill('#title', 'Other name');
      await click(all('.row')[0]);
      await says('Discard what you wrote?');
      await click('Cancel');
      equal(document.querySelector('#title').value, 'Other name');
      await click('Back');
      await click('Discard');
      await until('the item', () => document.querySelector('#item-title')?.textContent === 'Night server');
    });
    await check('what was being written survives a lock', async () => {
      await click('Edit');
      await fill('#title', 'Half written');
      await pause(700);
      await click('Lock');
      await until('the lock', () => document.querySelector('#secret'));
      if (document.body.innerText.includes('Night')) throw new Error('the item is still in sight');
      await enter(MASTER);
      await until('the draft', () => document.querySelector('#title')?.value === 'Half written');
      await click('Save');
      await until('the item', () => document.querySelector('#item-title')?.textContent === 'Half written');
    });
    await check('folders: create, move, rename and delete', async () => {
      await click('New folder');
      await fill('#folder-name', 'Home');
      await click('Save');
      await says('already a folder');
      await fill('#folder-name', 'Archive');
      await click('Save');
      await gone();
      await click('More');
      await click('Move to…');
      await click('Archive');
      await until('moved', async () => (await stored('Half written')).folder);
      await click('Archive');
      await until('the folder', () => titles().join() === 'Half written');
      await click(all('.folder').find((one) => one.textContent.includes('Archive')).querySelector('.options'));
      await click('Rename folder');
      await fill('#folder-name', 'Attic');
      await click('Save');
      await until('renamed', () => named('Attic'));
      await click(all('.folder').find((one) => one.textContent.includes('Attic')).querySelector('.options'));
      await click('Delete folder');
      await click('Delete folder');
      await until('gone', () => !named('Attic'));
      equal((await stored('Half written')).folder, null);
    });
    await check('search finds what can be seen and nothing hidden', async () => {
      await fill('#search', 'rio');
      await until('two', () => titles().join() === 'Río Bank,Savings');
      await fill('#search', 'Marea');
      await until('nothing', () => titles().length === 0);
      await click('Clear');
      await until('all', () => titles().length === 16);
    });
    await check('select all, delete, undo, and delete forever', async () => {
      await click('Favorites');
      const before = titles();
      await click('Select items');
      await click(document.querySelector('.bar label'));
      equal(all('.row[aria-pressed=true]').length, before.length);
      clean('chosen');
      await click('Delete');
      await until('empty', () => titles().length === 0);
      await click('Undo');
      await until('back', () => titles().join() === before.join());
      await click('All items');
      await open('Half written');
      await click('More');
      await click('Delete');
      await click('Deleted');
      await until('it is there', () => titles().join() === 'Half written');
      await until('and open', () => document.querySelector('#item-title')?.textContent === 'Half written');
      clean('deleted');
      await click('Delete all forever');
      await click('Delete forever');
      await until('nothing', () => titles().length === 0);
      await click('All items');
    });
    await check('files go in, come out and leave', async () => {
      await open('Garage code');
      await click(document.querySelector('.attach'));
      await says('attach.txt');
      await click(all('.square').find((one) => one.getAttribute('aria-label') === 'Save attach.txt'));
      await says('Saved without encryption');
      await click(all('.square').find((one) => one.getAttribute('aria-label') === 'Delete attach.txt'));
      await click('Delete');
      await until('gone', () => !document.querySelector('article').innerText.includes('attach.txt'));
    });
    await check('import from LastPass, once, and the file goes away', async () => {
      await menu('import');
      clean('import');
      await click('Choose the CSV file');
      await says('Found in “import.csv”');
      clean('import found');
      const boxes = all('dialog fieldset');
      equal(boxes.map((box) => box.querySelector('.why').textContent), ['Same name, kept in two ways', 'They are identical']);
      equal([...boxes[0].querySelectorAll('label:has(.best) small')][0].textContent.startsWith('Card · Line 4'), true);
      await until('the best ones', () => named('Import 2'));
      await click(boxes[0].querySelector('.all'));
      await until('all', () => named('Import 3'));
      await click(boxes[0].querySelector('label:has(.best)'));
      await click('Import 2');
      await says('2 items imported');
      await says('1 repeated item is in Deleted');
      await click('Move the CSV to the Trash');
      await gone();
      await open('Shop');
      await click('Show Password');
      equal(value('Password'), 'Marea,Cobre');
      await until('its folder', () => named('Bought / Online'));
      equal((await stored('Green card')).kind, 'card');
      await click('Deleted');
      equal(titles(), ['Green card']);
      await click('All items');
      await menu('import');
      await click('Choose the CSV file');
      await until('an error', () => document.querySelector('dialog .wrong'));
      await click('Cancel');
    });
    await check('the report and its way to an item', async () => {
      await menu('report');
      await says('passwords checked');
      clean('report');
      await click('Vela Air');
      await until('the item', () => document.querySelector('#item-title')?.textContent === 'Vela Air');
    });
    await check('the generator, and its copy', async () => {
      await menu('generator');
      await until('one', () => document.querySelector('output')?.textContent.length === 20);
      await click('Words');
      await until('words', () => document.querySelector('output').textContent.split('-').length === 5);
      clean('generator');
      const made = document.querySelector('output').textContent;
      await click('Copy');
      await until('the clipboard', async () => (await board()) === made);
      await click('Back');
    });
    await check('settings: both themes and both languages in every tab', async () => {
      await menu('settings');
      for (const [theme, language] of [['Light', 'Español'], ['Oscuro', 'English']]) {
        await click(theme);
        await click(language);
        for (const tab of all('dialog nav button')) { await click(tab); clean(`${theme} ${tab.textContent}`); }
        await click(all('dialog nav button')[0]);
      }
      equal(document.documentElement.dataset.theme, 'dark');
    });
    await check('what only the installed app can do says so', async () => {
      await click('Open at login');
      await says('Only the installed app can do it.');
      await click('Updates');
      await click('Look now');
      await says('This copy does not update itself.');
      await click('Quick panel');
      await click('Shortcut');
      await until('off', async () => (await invoke('settings')).shortcut === null);
      await click('Shortcut');
      await click('Security');
      await fill('#clear-after', '60');
      await until('60', async () => (await invoke('settings')).clear_after === 60);
    });
    await check('a backup, and nothing to bring from it', async () => {
      await click('Backup and import');
      await click('Back up');
      await says('Last backup');
      await click('Restore');
      await click('Choose file…');
      // The test puts the backup of a moment ago where it looks.
      await until('the file or an error', () => document.querySelector('#backup-secret, dialog .wrong'));
      await click('Cancel');
      await click('Close');
      await until('no reminder', () => !document.querySelector('.due'));
    });
    await check('another master password, and another recovery key', async () => {
      await menu('settings');
      await click('Security');
      await click('Change');
      clean('master');
      await fill('#master-current', 'fictional wrong');
      await fill('#master-new', NEXT);
      await fill('#master-again', NEXT);
      await click('Change');
      await says('That is not the master password.');
      await fill('#master-current', MASTER);
      await click('Change');
      const key = (await until('the key', () => document.querySelector('.key'))).textContent;
      clean('recovery key');
      // A lock takes the key away, and then it offers another one.
      await invoke('lock_now');
      await enter(NEXT);
      if (document.querySelector('.key')) throw new Error('the key is still in sight');
      await says('Get another recovery key');
      await click('Cancel');
      await click('Lock');
      await enter(MASTER);
      await says('That is not the master password.');
      await click('I forgot it');
      await fill('#secret', key.toLowerCase());
      await click('Unlock');
      await until('another password', () => document.querySelector('#master-new'));
      await refuses('password', () => invoke('change_password', { current: 'fictional wrong', password: NEXT }));
      await fill('#master-new', NEXT);
      await fill('#master-again', 'fictional other');
      await click('Continue');
      await says('are not the same');
      await fill('#master-again', NEXT);
      await click('Continue');
      await until('a new key', () => document.querySelector('.key')?.textContent !== key);
      await click('I have kept it in a safe place');
      await until('the list', () => titles().length === 17);
    });
    await check('the quick panel finds, copies and locks', async () => {
      await invoke('test_quick', { script: null });
      await until('it opens', () => invoke('test_quick', { script: 'void 0' }).catch(() => false));
      await pause(400);
      equal(await invoke('test_quick', { script: 'void 0' }), true);
      await pause(900);
      const script = `(async () => {
        const { invoke } = window.__TAURI_INTERNALS__;
        const pause = (ms) => new Promise((r) => setTimeout(r, ms));
        const { audit } = await import('/tests/audit.js');
        const input = document.querySelector('#quick-search');
        const found = audit().wrong;
        if (found.length) return invoke('test_report', { text: '✗ quick panel: ' + found.join(' | '), last: false });
        input.value = 'vela'; input.dispatchEvent(new Event('input', { bubbles: true }));
        await pause(300);
        input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
      })()`;
      await invoke('test_quick', { script });
      await until('the clipboard', async () => (await board()) === 'Brisa_44_Lince_Azul');
      await until('it closes', async () => !(await invoke('test_quick', { script: 'void 0' })));
      equal(document.body.innerText.includes('error'), false);
    });
  }

  if (PART === 2) {
    await check('it opens again as it was', async () => {
      equal((await invoke('settings')).clear_after, 60);
      await enter(MASTER);
      await says('That is not the master password.');
      await enter(NEXT);
      await until('the list', () => titles().length === 17);
    });
    await check('start over, and bring the backup into the empty Mac', async () => {
      await click('Lock');
      await click('I forgot it');
      await click('Start over without them');
      await click('Move the vault to the Trash');
      await until('welcome', () => document.querySelector('#master-new'));
      clean('welcome');
      await click('I have a backup');
      await until('the backup', () => document.querySelector('#secret'));
      await fill('#secret', 'fictional wrong');
      await click('Restore');
      await says('That does not open this backup.');
      // It was made before the change of password.
      await fill('#secret', MASTER);
      await click('Restore');
      await until('the list', () => titles().length === 17);
      await open('Luna Mail');
      await click(all('.square').find((one) => one.getAttribute('aria-label') === 'Save recovery-codes.txt'));
      await says('Saved without encryption');
    });
  }

  if (PART === 4) {
    await check('a damaged vault has a way out', async () => {
      await says('is damaged');
      clean('damaged');
      await click('Start over');
      await click('Move the vault to the Trash');
      await until('welcome', () => document.querySelector('#master-new'));
    });
    await check('a vault from nothing', async () => {
      await fill('#master-new', 'short');
      await click('Create vault');
      await says('Use at least 10 characters.');
      await fill('#master-new', NEXT);
      await fill('#master-again', NEXT);
      await click('Create vault');
      await until('the key', () => document.querySelector('.key'));
      await click('I have kept it in a safe place');
      await says('Your vault is empty');
      clean('empty');
    });
  }

  if (PART === 3) {
    await check('it locks by itself, and the clipboard clears', async () => {
      await enter(MASTER);
      await until('the list', () => titles().length === 15);
      await invoke('save_settings', { settings: { ...(await invoke('settings')), lock_after: 1, clear_after: 10 } });
      await open('Luna Mail');
      await click('Copy Password');
      await until('the clipboard', async () => (await board()) === 'Marea-Cobre-71-Nogal');
      await until('it clears', async () => (await board()) === null, 13_000);
      await until('it locks', () => document.querySelector('#secret'), 70_000);
      if (document.body.innerText.includes('Luna')) throw new Error('the item is still in sight');
      await refuses('locked', () => invoke('view', { place: { kind: 'all' }, search: '' }));
    });
  }

  await report(`part ${PART} ended`, true);
})().catch((error) => window.__TAURI_INTERNALS__.invoke('test_report', { text: `✗ the test broke\n    ${error?.message ?? JSON.stringify(error)}`, last: true }));
