// Exercise release checks with disposable files only. No installer is executed in these tests.
import { Buffer } from 'node:buffer';
import { test } from 'node:test';
import { deepEqual, equal, rejects, throws } from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { checkAssets, checkSource, inventory, outputs, verifyInventory, verifyWindowsPayload } from './desktop-release.mjs';

/** A unique directory prevents a previous package from satisfying any assertion. */
function scratch(t) {
  const directory = mkdtempSync(join(tmpdir(), 'storywriter-release-'));
  t.after(() => rmSync(directory, { recursive: true, force: true }));
  return directory;
}

test('desktop identities agree with both lockfiles and host-specific packaging', () => {
  const version = checkSource();
  const win = outputs('root', version, 'win32', 'x64');
  const linux = outputs('root', version, 'linux', 'x64');
  equal(win.installer.endsWith('StoryWriter_' + version + '_x64-setup.exe'), true);
  equal(linux.installer.endsWith('storytelling-ai-canvas_' + version + '_amd64.deb'), true);
  throws(() => outputs('root', version, 'darwin'));
});

test('an old installer, a missing worker or an unexpected payload cannot pass silently', (t) => {
  const dir = scratch(t);
  const assets = join(dir, 'assets');
  mkdirSync(assets);
  writeFileSync(join(dir, 'index.html'), '/assets/index-a.js /assets/index-a.css');
  for (const item of ['libertinus-notice.txt', 'storywriter.svg']) writeFileSync(join(dir, item), 'ok');
  for (const file of ['index-a.js', 'index-a.css', 'pdf.worker.min-a.mjs', 'craft.worker-a.js'])
    writeFileSync(join(assets, file), 'ok');
  throws(() => checkAssets(dir), /world-usage/);
  writeFileSync(join(assets, 'world-usage.worker-a.js'), 'ok');
  checkAssets(dir);
  writeFileSync(join(assets, 'private.jsonl'), 'private');
  throws(() => checkAssets(dir));
});

test('verify rehashes known paths and rejects stale, missing or altered outputs', async (t) => {
  const paths = outputs(scratch(t), '0.1.0', 'win32', 'x64');
  mkdirSync(dirname(paths.installer), { recursive: true });
  await rejects(inventory(paths));
  writeFileSync(paths.binary, 'binary');
  writeFileSync(paths.installer, 'installer');
  await rejects(inventory(paths, Date.now() + 10000), /Stale installer/);
  const record = await inventory(paths);
  deepEqual(record.files.map((file) => file.bytes), [9, 6]);
  writeFileSync(paths.manifest, JSON.stringify(record));
  await verifyInventory(paths);
  writeFileSync(paths.installer, 'different');
  await rejects(verifyInventory(paths), /differ/);
});

test('NSIS payload permits exactly the Tauri package marker substitution', () => {
  const standalone = Buffer.from('a__TAURI_BUNDLE_TYPE_VAR_UNKz');
  const payload = Buffer.from('a__TAURI_BUNDLE_TYPE_VAR_NSSz');
  verifyWindowsPayload(standalone, payload);
  throws(() => verifyWindowsPayload(standalone, standalone));
  throws(() => verifyWindowsPayload(Buffer.concat([standalone, standalone]), payload));
  throws(() => verifyWindowsPayload(Buffer.from('unrecognized'), payload));
  payload[0] = 2;
  throws(() => verifyWindowsPayload(standalone, payload));
});
